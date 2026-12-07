#!/usr/bin/env bash
# Regenerate the stored outputs of extractor v0(b) (Issue E11-07) for the
# fixtures in this directory. Run from anywhere inside the repository:
#
#   testdata/extract/code/regenerate.sh          # write expected/*.graph.json
#   testdata/extract/code/regenerate.sh --check  # compare only (exit 1 on a difference)
#
# The same cases are compared by `cargo test -p kd-graph --test extract`
# (outputs_equal_stored_expected_files). Review every diff of the stored files:
# they are the expected results, not caches.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"
DIR=testdata/extract/code
TARGET=x86_64-unknown-linux-gnu
CHECK=0
[ "${1:-}" = "--check" ] && CHECK=1

cargo build --quiet --locked -p kd-graph
BIN=target/debug/kd-graph

# name|fixture|arguments
CASES=(
  "lighting-domain.graph.json|lighting-domain|--config-name lighting-host"
  "feature-switch.default.graph.json|feature-switch|--config-name fixture"
  "feature-switch.extra.graph.json|feature-switch|--config-name fixture --features extra"
  "feature-switch.no-default.graph.json|feature-switch|--config-name fixture --no-default-features"
  "limits.graph.json|limits|--config-name fixture"
)

status=0
for c in "${CASES[@]}"; do
  IFS='|' read -r out fixture args <<<"$c"
  # shellcheck disable=SC2086 # args is a list of words on purpose
  bytes="$("$BIN" extract --manifest-path "$DIR/$fixture/Cargo.toml" --target "$TARGET" $args | base64)"
  if [ "$CHECK" = 1 ]; then
    if [ "$bytes" = "$(base64 <"$DIR/expected/$out")" ]; then
      echo "same: $out"
    else
      echo "DIFFERENT: $out"
      status=1
    fi
  else
    printf '%s' "$bytes" | base64 --decode >"$DIR/expected/$out"
    echo "wrote: $DIR/expected/$out"
  fi
done
"$BIN" check --digest "$DIR"/expected/*.graph.json
exit "$status"
