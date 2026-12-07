#!/usr/bin/env bash
# Checks of baseline D (Issue E05-04; EXP-01, LGT-001, LGT-003).
#
# Run by .github/workflows/baseline-statig.yml; a local run executes the same
# commands. Usage (from anywhere inside the repository):
#   benchmarks/statig/ci.sh [<harness report path>]
#
# Steps (all must pass; the script stops at the first failure):
#   1. cargo fmt --check
#   2. cargo clippy --all-targets --locked -- -D warnings
#   3. cargo test --locked                      (unit, boundary, table, property, compile-fail doctests)
#   4. cargo build --lib --locked --target thumbv7em-none-eabihf   (no_std, MCU target)
#   5. kd-harness run over every golden scenario with the KDH/1 adapter
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DIR="$ROOT/benchmarks/statig"
MANIFEST="$DIR/Cargo.toml"
REPORT="${1:-$DIR/target/harness-golden.json}"
TARGET="thumbv7em-none-eabihf"

cd "$ROOT"
echo "== commit: $(git rev-parse HEAD 2>/dev/null || echo unknown)"
rustc --version
cargo --version

step() {
  echo
  echo "== $*"
  "$@"
}

if command -v rustup >/dev/null 2>&1; then
  # rust-toolchain.toml lists the target; add it if the toolchain was
  # installed without it (scripts/ci/setup-rust.sh installs components only).
  rustup target add "$TARGET" >/dev/null
fi

step cargo fmt --manifest-path "$MANIFEST" --check
step cargo clippy --manifest-path "$MANIFEST" --all-targets --locked -- -D warnings
step cargo test --manifest-path "$MANIFEST" --locked
step cargo build --manifest-path "$MANIFEST" --lib --locked --target "$TARGET"
step cargo build --manifest-path "$MANIFEST" --locked --bin kdh-adapter
step cargo build -p kd-harness --locked --bins
step target/debug/kd-harness run --golden testdata/golden --out "$REPORT" \
  --source-commit "$(git rev-parse HEAD 2>/dev/null || echo unknown)" \
  -- "$DIR/target/debug/kdh-adapter"
echo
echo "== result: passed"
