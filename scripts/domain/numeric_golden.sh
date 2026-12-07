#!/usr/bin/env bash
# Numeric golden of baseline A (Issue E07-03; CORE-05, LGT-002).
#
# Builds scripts/domain/numeric_golden/dump_numeric.c against the sources of
# baseline A (benchmarks/c/src, unmodified) and writes its output to
# testdata/numeric/c-baseline-a-v1.tsv. The Rust tests
# (examples/cabin-lighting/domain/tests/numeric_golden.rs and
# examples/cabin-lighting/app/tests/time_golden.rs) compare the Rust results
# with every line of that file.
#
# Usage (from anywhere inside the repository):
#   scripts/domain/numeric_golden.sh           # regenerate the file
#   scripts/domain/numeric_golden.sh --check   # fail if the file is out of date
#
# Compiler: $CC (default cc), with the warning flags of baseline A.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

CC="${CC:-cc}"
OUT_DIR="target/numeric-golden"
GOLDEN="testdata/numeric/c-baseline-a-v1.tsv"
mkdir -p "$OUT_DIR"

"$CC" -std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion \
  -Ibenchmarks/c/include \
  -o "$OUT_DIR/dump_numeric" \
  scripts/domain/numeric_golden/dump_numeric.c \
  benchmarks/c/src/kd_lighting.c benchmarks/c/src/kd_deadline.c

"$OUT_DIR/dump_numeric" >"$OUT_DIR/c-baseline-a-v1.tsv"

if [ "${1:-}" = "--check" ]; then
  if diff -u "$GOLDEN" "$OUT_DIR/c-baseline-a-v1.tsv"; then
    echo "numeric golden: up to date ($GOLDEN, $(grep -vc '^#' "$GOLDEN") lines)"
  else
    echo "numeric golden: $GOLDEN differs from the output of baseline A; run scripts/domain/numeric_golden.sh" >&2
    exit 1
  fi
else
  mkdir -p "$(dirname "$GOLDEN")"
  cp "$OUT_DIR/c-baseline-a-v1.tsv" "$GOLDEN"
  echo "numeric golden: wrote $GOLDEN ($(grep -vc '^#' "$GOLDEN") lines)"
fi
