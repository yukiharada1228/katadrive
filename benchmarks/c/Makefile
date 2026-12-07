# Baseline A: lighting example in C11 (Issue E05-02).
#
# Usage (from the repository root):
#   make -C benchmarks/c test           # warnings-as-errors build + unit/boundary/property tests
#   make -C benchmarks/c compile-fail   # compile-fail tests (each must fail, its control must build)
#   make -C benchmarks/c no-heap-no-globals  # object symbol check (no malloc family, no writable data)
#   make -C benchmarks/c analyze        # clang --analyze, gcc -fanalyzer, cppcheck, clang-tidy (zero findings)
#   make -C benchmarks/c analyze-negative  # each analyzer must report a planted defect
#   make -C benchmarks/c format-check   # clang-format --dry-run --Werror
#   make -C benchmarks/c mutation-smoke # each hand-written defect must fail the tests
#   make -C benchmarks/c golden         # all golden scenarios through kd-harness
#   make -C benchmarks/c ci             # everything above, in that order
#
# Tools are taken from the environment: CC, CLANG, GCC_ANALYZER, CPPCHECK, CLANG_TIDY, CLANG_FORMAT, CARGO.
# The golden target writes to the default OUT (target/baseline-c), which the report names.

CC ?= cc
CLANG ?= clang
CPPCHECK ?= cppcheck
CLANG_TIDY ?= clang-tidy
CLANG_FORMAT ?= clang-format
GCC_ANALYZER ?= gcc
CARGO ?= cargo
NM ?= nm
PYTHON ?= python3

ROOT := ../..
OUT ?= $(ROOT)/target/baseline-c

# On macOS a clang-tidy that is not Apple's needs the SDK path for the C headers.
ifeq ($(shell uname -s),Darwin)
TIDY_SYSROOT ?= -isysroot $(shell xcrun --show-sdk-path)
endif

# Warning flags: ADR-0006 section 4 (-Wall -Wextra -Wpedantic -Werror, -std=c11 -O2 -g)
# plus the additional warnings listed in README.md section 4. Both GCC and Clang accept
# every flag below.
WARNINGS := -Wall -Wextra -Wpedantic -Werror \
	-Wconversion -Wsign-conversion -Wshadow -Wswitch-enum -Wswitch-default \
	-Wcast-qual -Wcast-align -Wstrict-prototypes -Wmissing-prototypes \
	-Wold-style-definition -Wundef -Wwrite-strings -Wpointer-arith \
	-Wformat=2 -Wnull-dereference -Wvla -Wdouble-promotion -Wfloat-equal
CSTD := -std=c11
CFLAGS ?= $(CSTD) -O2 -g -fno-common $(WARNINGS)
CPPFLAGS := -Iinclude

LIB_SRC := src/kd_lighting.c src/kd_deadline.c
LIB_OBJ := $(OUT)/kd_lighting.o $(OUT)/kd_deadline.o
HDR := include/kd_lighting.h include/kd_deadline.h

ADAPTER := $(OUT)/kdh_adapter
UNIT := $(OUT)/test_lighting

.PHONY: all build test compile-fail no-heap-no-globals analyze analyze-clang analyze-cppcheck \
	analyze-clang-tidy analyze-gcc analyze-negative format-check mutation-smoke golden ci clean

all: test

build: $(LIB_OBJ) $(ADAPTER) $(UNIT)

$(OUT):
	mkdir -p $@

$(OUT)/%.o: src/%.c $(HDR) | $(OUT)
	$(CC) $(CPPFLAGS) $(CFLAGS) -c -o $@ $<

$(OUT)/kdh_adapter.o: adapter/kdh_adapter.c $(HDR) | $(OUT)
	$(CC) $(CPPFLAGS) $(CFLAGS) -c -o $@ $<

$(ADAPTER): $(OUT)/kdh_adapter.o $(LIB_OBJ)
	$(CC) $(CFLAGS) -o $@ $^

$(OUT)/test_lighting.o: tests/test_lighting.c tests/kd_test.h $(HDR) | $(OUT)
	$(CC) $(CPPFLAGS) $(CFLAGS) -c -o $@ $<

$(UNIT): $(OUT)/test_lighting.o $(LIB_OBJ)
	$(CC) $(CFLAGS) -o $@ $^

test: $(UNIT) $(ADAPTER)
	$(UNIT)

# Each tests/compile_fail/*.c must be rejected by the compiler, and must compile
# when KD_COMPILE_FAIL_CONTROL is defined (so the failure comes from the line under test).
compile-fail: | $(OUT)
	@status=0; for f in tests/compile_fail/*.c; do \
	  if $(CC) $(CPPFLAGS) $(CFLAGS) -fsyntax-only $$f 2>$(OUT)/cf.log; then \
	    echo "COMPILE-FAIL NOT REJECTED: $$f"; status=1; \
	  elif ! $(CC) $(CPPFLAGS) $(CFLAGS) -DKD_COMPILE_FAIL_CONTROL -fsyntax-only $$f; then \
	    echo "COMPILE-FAIL CONTROL DOES NOT BUILD: $$f"; status=1; \
	  else \
	    echo "ok   rejected: $$f ($$(grep -m1 -E 'error' $(OUT)/cf.log | sed 's/^.*error: //'))"; \
	  fi; \
	done; exit $$status

# The library and the adapter must not reference the malloc family and must not
# define writable data (global or static variables). See README.md section 5.
# The negative object (tests/object_check_negative/) must be reported.
no-heap-no-globals: $(LIB_OBJ) $(OUT)/kdh_adapter.o $(OUT)/negative_global_and_heap.o
	$(PYTHON) scripts/check_objects.py --nm "$(NM)" $(LIB_OBJ) $(OUT)/kdh_adapter.o
	$(PYTHON) scripts/check_objects.py --nm "$(NM)" --expect-fail $(OUT)/negative_global_and_heap.o

$(OUT)/negative_global_and_heap.o: tests/object_check_negative/global_and_heap.c | $(OUT)
	$(CC) $(CSTD) -O0 -fno-common -c -o $@ $<

ANALYZE_SRC := $(LIB_SRC) adapter/kdh_adapter.c tests/test_lighting.c
NEGATIVE_SRC := tests/analyzer_negative/null_deref.c

# Four open-source analyzers; each must report nothing on ANALYZE_SRC.
analyze: analyze-clang analyze-gcc analyze-cppcheck analyze-clang-tidy

# Clang Static Analyzer; any diagnostic is an error.
analyze-clang:
	@for f in $(ANALYZE_SRC); do \
	  echo "clang --analyze $$f"; \
	  $(CLANG) --analyze -Xclang -analyzer-output=text -Xanalyzer -analyzer-werror \
	    $(CPPFLAGS) $(CSTD) -o /dev/null $$f || exit 1; \
	done

# GCC static analyzer (-fanalyzer). GCC_ANALYZER must be a real GCC (on macOS e.g. gcc-16).
analyze-gcc:
	@for f in $(ANALYZE_SRC); do \
	  echo "$(GCC_ANALYZER) -fanalyzer $$f"; \
	  $(GCC_ANALYZER) -fanalyzer -Werror $(CPPFLAGS) $(CSTD) -O2 -c -o /dev/null $$f || exit 1; \
	done

# cppcheck; suppressions are listed with reasons in cppcheck-suppressions.txt.
CPPCHECK_FLAGS := --std=c11 --enable=warning,style,performance,portability --inconclusive \
	--error-exitcode=1 --inline-suppr --suppressions-list=cppcheck-suppressions.txt \
	--check-level=exhaustive -Iinclude --quiet
analyze-cppcheck:
	$(CPPCHECK) $(CPPCHECK_FLAGS) $(ANALYZE_SRC)

# clang-tidy with .clang-tidy (WarningsAsErrors: '*').
analyze-clang-tidy:
	$(CLANG_TIDY) --quiet $(ANALYZE_SRC) -- $(CPPFLAGS) $(CSTD) $(TIDY_SYSROOT)

# Each analyzer must FAIL on the planted defect and name a null dereference in its
# output (shows that the gate can fail, and fails for the planted reason).
define expect_null_report
	@out=$$($(2) 2>&1); rc=$$?; \
	if [ $$rc -ne 0 ] && printf '%s' "$$out" | grep -qiE 'null pointer|nullpointer|null-dereference|nulldereference'; then \
	  echo "ok   $(1) reports: $$(printf '%s\n' "$$out" | grep -iE -m1 'null pointer|nullpointer|null-dereference|nulldereference' | sed 's/^.*null_deref.c://')"; \
	else echo "NOT DETECTED by $(1) (exit $$rc)"; printf '%s\n' "$$out"; exit 1; fi
endef

analyze-negative: analyze
	$(call expect_null_report,clang --analyze,$(CLANG) --analyze -Xanalyzer -analyzer-werror $(CSTD) -o /dev/null $(NEGATIVE_SRC))
	$(call expect_null_report,gcc -fanalyzer,$(GCC_ANALYZER) -fanalyzer -Werror $(CSTD) -O2 -c -o /dev/null $(NEGATIVE_SRC))
	$(call expect_null_report,cppcheck,$(CPPCHECK) $(CPPCHECK_FLAGS) $(NEGATIVE_SRC))
	$(call expect_null_report,clang-tidy,$(CLANG_TIDY) --quiet $(NEGATIVE_SRC) -- $(CSTD) $(TIDY_SYSROOT))

FORMAT_FILES := $(HDR) $(LIB_SRC) adapter/kdh_adapter.c tests/kd_test.h tests/test_lighting.c \
	$(wildcard tests/compile_fail/*.c) $(wildcard tests/object_check_negative/*.c) $(NEGATIVE_SRC)

# clang-format with .clang-format; fails on any difference.
format-check:
	$(CLANG_FORMAT) --dry-run --Werror $(FORMAT_FILES)

# All golden scenarios (testdata/golden) through kd-harness (E05-01).
golden: $(ADAPTER)
	cd $(ROOT) && $(CARGO) build -p kd-harness --locked --bin kd-harness
	cd $(ROOT) && target/debug/kd-harness run --golden testdata/golden --out target/baseline-c/golden.json \
	  --source-commit "$$(git rev-parse HEAD)" -- target/baseline-c/kdh_adapter

# Hand-written defects must each make the test binary fail (README.md section 6.3).
mutation-smoke:
	$(PYTHON) scripts/mutation_smoke.py --cc "$(CC)" --cflags "$(CSTD) -O2" --out $(OUT)

ci: format-check test compile-fail no-heap-no-globals analyze analyze-negative mutation-smoke golden

clean:
	rm -rf $(OUT)
