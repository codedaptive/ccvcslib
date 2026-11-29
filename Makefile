# ccvcslib targets. codeteam's zone.mk (MAKEFILES) supplies zone-test, zone-test-one, zone-check, zone-test-status
# and zone-clean; this file supplies the product's check, test-one, test, clippy and clean. One crate at the root.
CARGO ?= cargo
GROUP ?= unit
.PHONY: check test-one test clippy clean

# Type-check and lint together: the push gate and the zone check (one crate, so clippy covers what check does).
check:
	$(CARGO) clippy --offline --all-targets -- -D warnings

# Tests of one part, by DIR:
#   DIR=src or DIR=src/<module>       unit tests (GROUP=unit), the module's by name (filter: CARGO_TEST_ARGS)
#   DIR=tests or DIR=tests/<target>   integration tests (every target, or one)
test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@case "$(DIR)" in \
	  src) $(CARGO) test --offline --lib $(CARGO_TEST_ARGS) ;; \
	  src/*) mod=$$(echo "$(DIR)" | sed 's#^src/##; s#\.rs$$##; s#/#::#g'); \
	      $(CARGO) test --offline --lib "$$mod" $(CARGO_TEST_ARGS) ;; \
	  tests) $(CARGO) test --offline --tests $(CARGO_TEST_ARGS) ;; \
	  tests/*) t=$$(echo "$(DIR)" | sed 's#^tests/##; s#\.rs$$##; s#/.*##'); \
	      $(CARGO) test --offline --test "$$t" $(CARGO_TEST_ARGS) ;; \
	  .|"") $(CARGO) test --offline $(CARGO_TEST_ARGS) ;; \
	  *) echo "test-one: DIR form not known: $(DIR)"; exit 2 ;; \
	esac

# Every test: unit with GROUP=unit, unit and integration otherwise.
test:
	@if [ "$(GROUP)" = unit ]; then $(CARGO) test --offline --lib; else $(CARGO) test --offline; fi

clippy:
	$(CARGO) clippy --offline --all-targets -- -D warnings

clean:
	$(CARGO) clean
