#!/usr/bin/env bash
# Install the Rust toolchain pinned in rust-toolchain.toml (Issue E04-05, OPS-01).
#
# The channel is read from rust-toolchain.toml so that the version is written
# in one place only (ADR-0006). A no-op when the toolchain is already installed.
# Requires rustup (https://rustup.rs/).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
channel="$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$ROOT/rust-toolchain.toml")"
if [ -z "$channel" ]; then
  echo "setup-rust.sh: no channel in rust-toolchain.toml" >&2
  exit 2
fi

rustup toolchain install "$channel" --profile minimal \
  --component rustfmt --component clippy --no-self-update
cd "$ROOT"
rustup --version
rustc --version
cargo --version
