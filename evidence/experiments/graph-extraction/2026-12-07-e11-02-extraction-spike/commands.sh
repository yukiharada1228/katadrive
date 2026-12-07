#!/usr/bin/env bash
# Commands executed for this record (run from the repository root).
set -eu
rustup component add rust-analyzer --toolchain 1.97.1   # once
spikes/e11-02-graph-extraction/scripts/run-spike.sh \
  evidence/experiments/graph-extraction/2026-12-07-e11-02-extraction-spike
(cd spikes/e11-02-graph-extraction/probes && cargo fmt --check \
  && cargo clippy --release --locked --all-targets -- -D warnings \
  && cargo test --release --locked)
(cd spikes/e11-02-graph-extraction/fixture && cargo fmt --check \
  && cargo clippy --locked --all-targets --all-features -- -D warnings \
  && cargo test --locked --features welcome)
