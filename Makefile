CARGO ?= cargo
GROUP ?= unit
TING_DIR := $(CURDIR)/.ccting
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
	$(CARGO) clean

tingclean:
	@if [ ! -d "$(TING_DIR)" ]; then echo "tingclean: no Ting index in $(CURDIR)"; exit 0; fi; \
	listing() { ls -d "$(TING_DIR)"/ccting*.db "$(TING_DIR)"/ccting*.db-* "$(TING_DIR)"/writer.pid 2>/dev/null; }; \
	confirm_closed() { \
	  seen=$$(lsof -t "$$@" 2>&1); lrc=$$?; \
	  if [ "$$lrc" = 1 ] && [ -z "$$seen" ]; then return 0; fi; \
	  case "$$lrc" in 0|1) if [ -n "$$seen" ] && [ -z "$$(printf '%s' "$$seen" | tr -d '0-9\n')" ]; then echo "tingclean: Ting files in $(TING_DIR) are open (pids" $$seen"); nothing removed"; exit 1; fi;; esac; \
	  echo "tingclean: lsof could not confirm $(TING_DIR) is closed (exit $$lrc: $$seen); nothing removed"; exit 1; \
	}; \
	files=$$(listing); \
	if [ -n "$$files" ]; then \
	  for tool in lsof ps python3; do \
	    if ! command -v $$tool >/dev/null 2>&1; then echo "tingclean: $$tool not found, cannot confirm the index is closed; nothing removed"; exit 1; fi; \
	  done; \
	  confirm_closed $$files; \
	  if [ -f "$(TING_DIR)/writer.pid" ]; then \
	    writer=$$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("pid", ""))' "$(TING_DIR)/writer.pid" 2>/dev/null); \
	    case "$$writer" in ''|*[!0-9]*) echo "tingclean: cannot read the writer pid in $(TING_DIR)/writer.pid; nothing removed"; exit 1;; esac; \
	    alive=$$(ps -p "$$writer" -o pid= 2>&1); prc=$$?; \
	    alive=$$(printf '%s' "$$alive" | tr -d ' '); \
	    if [ "$$prc" = 0 ] && [ "$$alive" = "$$writer" ]; then echo "tingclean: Ting writer pid $$writer is still running; nothing removed"; exit 1; \
	    elif [ "$$prc" != 1 ] || [ -n "$$alive" ]; then echo "tingclean: ps could not confirm writer pid $$writer has ended (exit $$prc: $$alive); nothing removed"; exit 1; fi; \
	  fi; \
	fi; \
	if command -v ccting >/dev/null 2>&1; then ccting project remove "$(CURDIR)" >/dev/null 2>&1 || true; fi; \
	files=$$(listing); \
	if [ -n "$$files" ]; then confirm_closed $$files; fi; \
	bytes=0; \
	for f in $$files; do bytes=$$((bytes + $$(wc -c < "$$f"))); rm -f "$$f"; done; \
	echo "tingclean: removed $$bytes bytes of Ting index from $(TING_DIR)"
