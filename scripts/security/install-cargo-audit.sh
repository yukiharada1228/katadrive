#!/usr/bin/env bash
# Install the pinned cargo-audit (Issue E26-02; SEC-01, OPS-01).
#
# The version is written here only. `--locked` builds cargo-audit with its own
# Cargo.lock, so its dependency versions are fixed as well.
# A no-op when the pinned version is already installed.
set -euo pipefail

CARGO_AUDIT_VERSION="0.22.2"

if cargo audit --version 2>/dev/null | grep -q " ${CARGO_AUDIT_VERSION}\$"; then
  echo "cargo-audit ${CARGO_AUDIT_VERSION} is already installed"
else
  cargo install cargo-audit --version "${CARGO_AUDIT_VERSION}" --locked
fi
cargo audit --version
