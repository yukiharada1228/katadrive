#!/usr/bin/env bash
# Local verification of baseline A (Issue E05-02). Run from the repository root
# on a clean worktree. Logs go to logs/ with the repository root, the home
# directory and the macOS SDK path replaced by <repo>, <home> and <sdk>
# (evidence/README.md section 5).
#
# Tools used on 2026-12-07 (macOS, arm64): Apple clang (cc, clang), Homebrew
# gcc-16 and cppcheck, clang-tidy 23.1.6 and clang-format 21.1.8 from PyPI via uvx.
set -u

EV=evidence/test/2026-12-07-e05-02-baseline-c
mkdir -p "$EV/logs" "$EV/out"
: >"$EV/logs/exit-codes.txt"
SDK="$(xcrun --show-sdk-path 2>/dev/null || echo /nonexistent-sdk)"
TIDY="uvx --from clang-tidy@23.1.6 clang-tidy"
FMT="uvx clang-format@21.1.8"

run() {
  name="$1"
  shift
  "$@" >"$EV/logs/$name.raw" 2>&1
  rc=$?
  sed -e "s|$PWD|<repo>|g" -e "s|$HOME|<home>|g" -e "s|$SDK|<sdk>|g" "$EV/logs/$name.raw" >"$EV/logs/$name.log"
  rm -f "$EV/logs/$name.raw"
  echo "$name exit=$rc" | tee -a "$EV/logs/exit-codes.txt"
}

run tool-versions sh -c "uname -sm; sw_vers -productVersion; cc --version | head -n 1; clang --version | head -n 1; gcc-16 --version | head -n 1; cppcheck --version; $TIDY --version | head -n 3; $FMT --version; python3 --version; make --version | head -n 1; rustc --version; cargo --version; git rev-parse HEAD; git status --porcelain | wc -l"

# The whole gate with Apple clang as CC (what `make ci` runs, in order).
run make-ci make -C benchmarks/c clean ci GCC_ANALYZER=gcc-16 CLANG_TIDY="$TIDY" CLANG_FORMAT="$FMT"
cp target/baseline-c/golden.json "$EV/out/golden.json"

# Same build, tests, compile-fail and object check with GCC 16 as CC.
run gcc16-build-test make -C benchmarks/c OUT=../../target/baseline-c-gcc CC=gcc-16 clean test compile-fail no-heap-no-globals

# Property tests with a second seed (the seed is printed; failures print a replay line).
run property-seed-12345 env KD_PROP_SEED=12345 target/baseline-c/test_lighting

# Repository checks touched by this change.
run action-pins python3 scripts/security/check_action_pins.py
run claims python3 scripts/check_claims/check_claims.py
