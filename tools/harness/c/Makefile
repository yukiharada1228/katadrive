# C harness build (Issues E04-05, E05-01).
#
# - harness_selftest: build-frame self-test (E04-05). Compiles C11 with the
#   warning flags of ADR-0006 §4 and checks fixed-width type sizes.
# - dummy_adapter: the C dummy adapter used to test kd-harness itself
#   (E05-01, docs/development/harness.md §6). It is not a lighting
#   implementation. The C baseline (E05-02) and the C ABI adapter (E16-04)
#   bring their own adapters.
# Target (arm-none-eabi-gcc) builds are added later (E10-01 / E16-03).
#
# Usage (from the repository root):
#   make -C tools/harness/c test          # build both, run the self-test
#   make -C tools/harness/c dummy         # build only the dummy adapter
#   make -C tools/harness/c CC=gcc test   # what CI runs on ubuntu-24.04

CC ?= cc
# Host flags from ADR-0006 §4: same warnings as the target, -std=c11 -O2 -g.
CFLAGS ?= -std=c11 -O2 -g -Wall -Wextra -Wpedantic -Werror
# Build outputs stay under the Cargo target directory (ignored by git).
OUT ?= ../../../target/c-harness

SELFTEST := $(OUT)/harness_selftest
DUMMY := $(OUT)/dummy_adapter

.PHONY: all build dummy test clean

all: test

build: $(SELFTEST) $(DUMMY)

dummy: $(DUMMY)

$(SELFTEST): src/harness_selftest.c | $(OUT)
	$(CC) $(CFLAGS) -o $@ src/harness_selftest.c

$(DUMMY): src/dummy_adapter.c | $(OUT)
	$(CC) $(CFLAGS) -o $@ src/dummy_adapter.c

$(OUT):
	mkdir -p $@

test: $(SELFTEST) $(DUMMY)
	$(SELFTEST)

clean:
	rm -rf $(OUT)
