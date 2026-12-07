#!/usr/bin/env bash
# Checks of baseline B (Issue E05-03; requirement IDs EXP-01, LGT-001..LGT-005).
#
# Run from anywhere inside the repository. CI runs this script through
# `scripts/ci/check.sh baseline-rust` (.github/workflows/ci-baseline-rust.yml).
#
# Steps (all must pass; the script stops at the first failure):
#   1. fmt        cargo fmt --check
#   2. clippy     cargo clippy --all-targets --locked -- -D warnings
#   3. test       cargo test --locked (unit, boundary, property, scenario,
#                 deadline, compile-fail doctests)
#   4. no-std     cargo build --lib for thumbv7em-none-eabihf (no std there)
#   5. no-alloc   the library sources use neither `alloc` nor `std`, and the
#                 library has no normal (non-dev) dependency
#   6. golden     kd-harness runs every golden scenario (testdata/golden)
#                 against the KDH/1 adapter; every scenario must pass
#
# The golden report is written to target/ci-logs/baseline-rust-golden.json
# (git-ignored). Pass --source-commit through the env var SOURCE_COMMIT to
# record it in the report.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
MANIFEST="benchmarks/rust/Cargo.toml"
TARGET="thumbv7em-none-eabihf"

step() { printf '\n== baseline-rust: %s\n' "$1"; }

step "1 fmt"
cargo fmt --manifest-path "$MANIFEST" --check

step "2 clippy"
cargo clippy --manifest-path "$MANIFEST" --all-targets --locked -- -D warnings

step "3 test"
cargo test --manifest-path "$MANIFEST" --locked

step "4 no-std build ($TARGET)"
if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
  # rust-toolchain.toml lists the target; install it if the toolchain was
  # installed without it.
  rustup target add "$TARGET"
fi
cargo build --manifest-path "$MANIFEST" --lib --locked --target "$TARGET"

step "5 no-alloc and no dependencies"
# The library (not the adapter in src/bin) must not name alloc or std.
if grep -rnE '\b(extern crate (alloc|std)|alloc::|std::)' benchmarks/rust/src --include='*.rs' \
  --exclude-dir=bin; then
  echo "baseline-rust: the library uses alloc or std (lines above)" >&2
  exit 1
fi
grep -qx '#!\[no_std\]' benchmarks/rust/src/lib.rs || {
  echo "baseline-rust: src/lib.rs is not #![no_std]" >&2
  exit 1
}
deps="$(cargo tree --manifest-path "$MANIFEST" --locked -e normal,build --prefix none \
  --target "$TARGET" | sort -u)"
echo "$deps"
if [ "$(printf '%s\n' "$deps" | grep -cv '^baseline-b ')" -ne 0 ]; then
  echo "baseline-rust: the library has a normal or build dependency" >&2
  exit 1
fi

step "6 golden scenarios (kd-harness)"
cargo build -p kd-harness --locked --bins
cargo build --manifest-path "$MANIFEST" --locked --bin baseline-b-adapter
mkdir -p target/ci-logs
args=(run --golden testdata/golden --out target/ci-logs/baseline-rust-golden.json)
if [ -n "${SOURCE_COMMIT:-}" ]; then
  args+=(--source-commit "$SOURCE_COMMIT")
fi
target/debug/kd-harness "${args[@]}" -- benchmarks/rust/target/debug/baseline-b-adapter

echo
echo "baseline-rust: all steps passed"
