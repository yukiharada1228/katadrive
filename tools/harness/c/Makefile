# C harness build frame (Issue E04-05).
#
# This is only the build frame: it compiles and runs a self-test with the host
# C compiler and the warning flags of ADR-0006 §4. The real C-side harness
# (adapters for the C baseline and the C ABI) is added by E05-01 / E16-04.
# Target (arm-none-eabi-gcc) builds are added later (E10-01 / E16-03).
#
# Usage (from the repository root):
#   make -C tools/harness/c test          # build and run the self-test
#   make -C tools/harness/c CC=gcc test   # what CI runs on ubuntu-latest

CC ?= cc
# Host flags from ADR-0006 §4: same warnings as the target, -std=c11 -O2 -g.
CFLAGS ?= -std=c11 -O2 -g -Wall -Wextra -Wpedantic -Werror
# Build outputs stay under the Cargo target directory (ignored by git).
OUT ?= ../../../target/c-harness

SRCS := src/harness_selftest.c
BIN := $(OUT)/harness_selftest

.PHONY: all build test clean

all: test

build: $(BIN)

$(BIN): $(SRCS) | $(OUT)
	$(CC) $(CFLAGS) -o $@ $(SRCS)

$(OUT):
	mkdir -p $@

test: $(BIN)
	$(BIN)

clean:
	rm -rf $(OUT)
