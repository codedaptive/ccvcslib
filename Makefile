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
	if command -v ccting >/dev/null 2>&1; then ccting project remove "$(CURDIR)" >/dev/null 2>&1 || true; fi; \
	files=$$(ls -d "$(TING_DIR)"/ccting*.db "$(TING_DIR)"/ccting*.db-* "$(TING_DIR)"/writer.pid 2>/dev/null); \
	if [ -z "$$files" ]; then echo "tingclean: removed 0 bytes of Ting index from $(TING_DIR)"; exit 0; fi; \
	for tool in lsof ps python3; do \
	  if ! command -v $$tool >/dev/null 2>&1; then echo "tingclean: $$tool not found, cannot confirm the index is closed; nothing removed"; exit 1; fi; \
	done; \
	seen=$$(lsof -t $$files 2>&1); \
	if [ -n "$$(printf '%s' "$$seen" | tr -d '0-9 \n')" ]; then echo "tingclean: lsof could not confirm $(TING_DIR) is closed ($$seen); nothing removed"; exit 1; fi; \
	if [ -n "$$seen" ]; then echo "tingclean: Ting files in $(TING_DIR) are open (pids $$seen); nothing removed"; exit 1; fi; \
	if [ -f "$(TING_DIR)/writer.pid" ]; then \
	  writer=$$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("pid", ""))' "$(TING_DIR)/writer.pid" 2>/dev/null); \
	  case "$$writer" in ''|*[!0-9]*) echo "tingclean: cannot read the writer pid in $(TING_DIR)/writer.pid; nothing removed"; exit 1;; esac; \
	  if ps -p "$$writer" >/dev/null 2>&1; then echo "tingclean: Ting writer pid $$writer is still running; nothing removed"; exit 1; fi; \
	fi; \
	bytes=0; \
	for f in $$files; do bytes=$$((bytes + $$(wc -c < "$$f"))); rm -f "$$f"; done; \
	echo "tingclean: removed $$bytes bytes of Ting index from $(TING_DIR)"
