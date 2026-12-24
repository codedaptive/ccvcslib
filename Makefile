CARGO ?= cargo
GROUP ?= unit
.PHONY: check test-one test clippy clean tingclean

check:
	$(CARGO) clippy --offline --workspace --all-targets -- -D warnings

test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@case "$(DIR)" in \
	  src) $(CARGO) test --offline --lib $(CARGO_TEST_ARGS) ;; \
	  src/*) mod=$$(echo "$(DIR)" | sed 's#^src/##; s#\.rs$$##; s#/#::#g'); \
	      out=$$($(CARGO) test --offline --lib "$$mod" $(CARGO_TEST_ARGS) 2>&1); rc=$$?; printf '%s\n' "$$out"; \
	      [ $$rc -eq 0 ] || exit $$rc; \
	      printf '%s\n' "$$out" | grep -Eq 'test result: ok\. [1-9]' || { echo "test-one: no test matched $(DIR)"; exit 1; } ;; \
	  crates/*) c=$$(echo "$(DIR)" | sed 's#^crates/##; s#/.*##'); \
	      $(CARGO) test --offline -p "$$c" $(CARGO_TEST_ARGS) ;; \
	  tests) $(CARGO) test --offline --tests $(CARGO_TEST_ARGS) ;; \
	  tests/*) t=$$(echo "$(DIR)" | sed 's#^tests/##; s#\.rs$$##; s#/.*##'); \
	      $(CARGO) test --offline --test "$$t" $(CARGO_TEST_ARGS) ;; \
	  .|"") $(CARGO) test --offline --workspace $(CARGO_TEST_ARGS) ;; \
	  *) echo "test-one: DIR form not known: $(DIR)"; exit 2 ;; \
	esac

test:
	@if [ "$(GROUP)" = unit ]; then $(CARGO) test --offline --workspace --lib; else $(CARGO) test --offline --workspace; fi

clippy:
	$(CARGO) clippy --offline --workspace --all-targets -- -D warnings

clean:
	@top=$$(pwd -P); nl=$$(printf '\nx'); nl=$${nl%x}; \
	for d in target cargo-target; do if [ -L "$$d" ]; then echo "clean: $$top/$$d is a symlink and may be shared build output; not cleaned"; exit 1; fi; done; \
	if [ -n "$${CARGO_TARGET_DIR:-}" ]; then \
	  t=$$(cd "$$CARGO_TARGET_DIR" 2>/dev/null && pwd -P) || { echo "clean: no build output at $$CARGO_TARGET_DIR; nothing to clean"; exit 0; }; \
	  case "$$t" in "$$top"/*) ;; *) echo "clean: build output $$t is outside this checkout and may be shared; not cleaned"; exit 0;; esac; \
	elif [ ! -e target ] && [ ! -e cargo-target ]; then echo "clean: no build output in $$top; nothing to clean"; exit 0; fi; \
	if [ -z "$${CARGO_TARGET_DIR:-}" ]; then \
	  if [ -n "$${CARGO_BUILD_TARGET_DIR:-}" ]; then echo "clean: CARGO_BUILD_TARGET_DIR=$$CARGO_BUILD_TARGET_DIR sets the build output and it may be shared; not cleaned"; exit 1; fi; \
	  d="$$top"; cfgs=""; \
	  while :; do cfgs="$$cfgs$$nl$$d/.cargo/config$$nl$$d/.cargo/config.toml"; [ "$$d" = / ] && break; d=$${d%/*}; [ -n "$$d" ] || d=/; done; \
	  home="$${CARGO_HOME:-$$HOME/.cargo}"; cfgs="$$cfgs$$nl$$home/config$$nl$$home/config.toml"; \
	  set -f; IFS=$$nl; set -- $$cfgs; unset IFS; set +f; \
	  for f in "$$@"; do \
	    [ -f "$$f" ] || continue; \
	    td=$$(python3 -I -c 'import sys,tomllib; print(tomllib.load(open(sys.argv[1],"rb")).get("build",{}).get("target-dir",""))' "$$f" 2>&1) || { echo "clean: cannot read $$f ($$td); not cleaned"; exit 1; }; \
	    if [ -n "$$td" ]; then echo "clean: $$f sets build.target-dir = $$td, which may be shared; not cleaned"; exit 1; fi; \
	  done; \
	fi; \
	echo "$(CARGO) clean"; $(CARGO) clean

tingclean:
	@top=$$(pwd -P); dir="$$top/.ccting"; nl=$$(printf '\nx'); nl=$${nl%x}; \
	if [ -L "$$dir" ]; then echo "tingclean: $$dir is a symlink and may be another checkout's index; nothing removed"; exit 1; fi; \
	if [ ! -d "$$dir" ]; then echo "tingclean: no Ting index in $$top"; exit 0; fi; \
	listing() { \
	  for f in "$$dir"/*; do \
	    [ -e "$$f" ] || [ -L "$$f" ] || continue; \
	    n=$${f##*/}; \
	    case "$$n" in *.db-shm|*.db-wal) b=$${n%-*}; [ -f "$$dir/$$b" ] || continue;; *) b=$$n;; esac; \
	    case "$$b" in \
	      ccting.db|ccting-search.db|ccting-search-delta.db) ;; \
	      writer.pid) [ "$$b" = "$$n" ] || continue;; \
	      ccting-search-base-*.db) d=$${b#ccting-search-base-}; d=$${d%.db}; case "$$d" in ''|*[!0-9]*) continue;; esac;; \
	      *) continue;; \
	    esac; \
	    printf '%s\n' "$$f"; \
	  done; \
	}; \
	confirm_safe() { \
	  for f in "$$@"; do if [ -L "$$f" ]; then echo "tingclean: $$f is a symlink and may point into another index; nothing removed"; exit 1; fi; done; \
	  for f in "$$@"; do \
	    case "$${f##*/}" in \
	      ccting.db) want="'nodes','edges','files','project_metadata'"; n=4;; \
	      ccting-search.db) want="'search_docs','search_meta'"; n=2;; \
	      ccting-search-*.db) want="'iix_doclens','iix_termfreqs'"; n=2;; \
	      *) continue;; \
	    esac; \
	    got=$$(sqlite3 "file:$$f?mode=ro&immutable=1" "select count(*) from sqlite_master where type='table' and name in ($$want)" 2>&1); \
	    if [ "$$got" != "$$n" ]; then echo "tingclean: $$f is not a Ting index database ($$got); nothing removed"; exit 1; fi; \
	  done; \
	  seen=$$(lsof -t "$$@" 2>&1); lrc=$$?; \
	  if [ "$$lrc" = 1 ] && [ -z "$$seen" ]; then return 0; fi; \
	  case "$$lrc" in 0|1) if [ -n "$$seen" ] && [ -z "$$(printf '%s' "$$seen" | tr -d '0-9\n')" ]; then echo "tingclean: Ting files in $$dir are open (pids" $$seen"); nothing removed"; exit 1; fi;; esac; \
	  echo "tingclean: lsof could not confirm $$dir is closed (exit $$lrc: $$seen); nothing removed"; exit 1; \
	}; \
	files=$$(listing); \
	if [ -n "$$files" ]; then \
	  for tool in lsof ps python3 sqlite3; do \
	    if ! command -v $$tool >/dev/null 2>&1; then echo "tingclean: $$tool not found, cannot confirm the index is Ting's and closed; nothing removed"; exit 1; fi; \
	  done; \
	  set -f; IFS=$$nl; set -- $$files; unset IFS; set +f; confirm_safe "$$@"; \
	  if [ -f "$$dir/writer.pid" ]; then \
	    writer=$$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("pid", ""))' "$$dir/writer.pid" 2>/dev/null); \
	    case "$$writer" in ''|*[!0-9]*) echo "tingclean: cannot read the writer pid in $$dir/writer.pid; nothing removed"; exit 1;; esac; \
	    alive=$$(ps -p "$$writer" -o pid= 2>&1); prc=$$?; \
	    alive=$$(printf '%s' "$$alive" | tr -d ' '); \
	    if [ "$$prc" = 0 ] && [ "$$alive" = "$$writer" ]; then echo "tingclean: Ting writer pid $$writer is still running; nothing removed"; exit 1; \
	    elif [ "$$prc" != 1 ] || [ -n "$$alive" ]; then echo "tingclean: ps could not confirm writer pid $$writer has ended (exit $$prc: $$alive); nothing removed"; exit 1; fi; \
	  fi; \
	fi; \
	if command -v ccting >/dev/null 2>&1 && [ -f "$$dir/ccting.db" ] && [ ! -L "$$dir/ccting.db" ]; then \
	  before=$$(ccting project list 2>/dev/null | awk -F'  ' '{print $$1}'); \
	  if printf '%s\n' "$$before" | grep -Fxq -- "$$top"; then \
	    ccting project remove "$$top" >/dev/null 2>&1; \
	    after=$$(ccting project list 2>/dev/null | awk -F'  ' '{print $$1}'); \
	    lost=""; set -f; IFS=$$nl; \
	    for e in $$before; do [ "$$e" = "$$top" ] && continue; printf '%s\n' "$$after" | grep -Fxq -- "$$e" || lost="$$lost $$e"; done; \
	    unset IFS; set +f; \
	    if [ -n "$$lost" ]; then echo "tingclean: ccting project remove also unregistered:$$lost; nothing removed, re-register it"; exit 1; fi; \
	  fi; \
	fi; \
	files=$$(listing); \
	set -f; IFS=$$nl; set -- $$files; unset IFS; set +f; if [ -n "$$files" ]; then confirm_safe "$$@"; fi; \
	bytes=0; \
	for f in "$$@"; do \
	  sz=$$(wc -c < "$$f" 2>/dev/null) || sz=0; \
	  err=$$(rm -f -- "$$f" 2>&1); \
	  if [ -e "$$f" ] || [ -L "$$f" ]; then echo "tingclean: could not remove $$f ($$err); stopped after removing $$bytes bytes from $$dir"; exit 1; fi; \
	  bytes=$$((bytes + sz)); \
	done; \
	echo "tingclean: removed $$bytes bytes of Ting index from $$dir"
