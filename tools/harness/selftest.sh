#!/usr/bin/env bash
# Self-test of the scenario runner with the C and the Rust dummy adapters
# (Issue E05-01; requirement IDs EXP-01, VFY-01, LGT-006).
#
# Runs the same `kd-harness run` command for both languages:
#   - the correct dummy on the toy fixtures       -> must exit 0 (all passed)
#   - each deliberate defect (wrap, ack, tick, crash) -> must exit 1 and be
#     reported at the expected scenario/step/field (check_selftest.py)
#   - every golden scenario in testdata/golden    -> must exit 1 (the dummies
#     are not lighting implementations) and list every scenario in the JSON
# and checks that the C and Rust reports agree scenario by scenario.
#
# Usage (from anywhere inside the repository):
#   tools/harness/selftest.sh            # CC defaults to cc
#   CC=gcc tools/harness/selftest.sh     # what CI runs on ubuntu-24.04
# Reports: target/harness-selftest/<lang>-<case>.json (git-ignored).
# The CI check `scripts/ci/check.sh harness` runs this script.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

OUT="target/harness-selftest"
FIXTURES="tools/harness/tests/fixtures/toy"
GOLDEN="testdata/golden"
HARNESS="target/debug/kd-harness"
COMMIT="$(git rev-parse HEAD 2>/dev/null || echo unknown)"

rm -rf "$OUT"
mkdir -p "$OUT"

make -C tools/harness/c CC="${CC:-cc}" dummy
cargo build -p kd-harness --locked --bins

adapter_of() {
  case "$1" in
    c) echo "target/c-harness/dummy_adapter" ;;
    rust) echo "target/debug/kd-harness-dummy" ;;
  esac
}

status=0
# expect <report name> <expected exit code> <kd-harness run arguments...>
expect() {
  local name="$1" want="$2"
  shift 2
  local got=0
  "$HARNESS" run --quiet --source-commit "$COMMIT" --out "$OUT/$name.json" "$@" || got=$?
  if [ "$got" -eq "$want" ]; then
    echo "ok    $name (exit $got)"
  else
    echo "FAIL  $name: exit $got, expected $want"
    status=1
  fi
}

for lang in c rust; do
  adapter="$(adapter_of "$lang")"
  expect "$lang-correct" 0 --golden "$FIXTURES" -- "$adapter"
  for bug in wrap ack tick crash; do
    expect "$lang-bug-$bug" 1 --golden "$FIXTURES" -- "$adapter" --bug "$bug"
  done
  expect "$lang-golden" 1 --golden "$GOLDEN" -- "$adapter"
done

python3 tools/harness/check_selftest.py "$OUT" "$GOLDEN" || status=1

if [ "$status" -eq 0 ]; then
  echo "harness selftest: passed"
else
  echo "harness selftest: FAILED"
fi
exit "$status"
