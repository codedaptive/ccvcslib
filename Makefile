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

clean: tingclean
	$(CARGO) clean

tingclean:
	@if [ -d "$(TING_DIR)" ]; then \
	  if command -v ccting >/dev/null 2>&1; then ccting project remove "$(CURDIR)" >/dev/null 2>&1 || true; fi; \
	  bytes=0; \
	  for f in "$(TING_DIR)"/ccting*.db "$(TING_DIR)"/ccting*.db-* "$(TING_DIR)"/writer.pid; do \
	    if [ -f "$$f" ]; then bytes=$$((bytes + $$(wc -c < "$$f"))); rm -f "$$f"; fi; \
	  done; \
	  echo "tingclean: removed $$bytes bytes of Ting index from $(TING_DIR)"; \
	else \
	  echo "tingclean: no Ting index in $(CURDIR)"; \
	fi
