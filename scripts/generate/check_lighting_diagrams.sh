#!/usr/bin/env bash
# Staleness and completeness check of the generated lighting state diagrams
# (Issue E13-02, requirement ID GEN-01).
#
#  1. Staleness: `kd-generate check` regenerates generated/lighting from the
#     lighting graph in memory and compares it byte for byte (header included)
#     with the committed files. A changed transition in the graph without
#     regenerated diagrams exits 1 here.
#  2. Completeness: the Mermaid and DOT diagrams are parsed back and their
#     edge sets (row_id, state, event, guard, next_state) must equal the E06-01
#     transition table docs/requirements/lighting-transitions.csv. A changed
#     transition in the table without an updated graph and diagrams exits 1
#     here.
#
# Usage: scripts/generate/check_lighting_diagrams.sh   (exit 0 = passed, 1 = failed)
# Regenerate: see generated/README.md.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
PY="${PYTHON:-python3}"

GRAPH=testdata/graph/lighting-sample.json
OUT=generated/lighting
TABLE=docs/requirements/lighting-transitions.csv

cargo build --locked --quiet -p kd-generate
BIN="$ROOT/target/debug/kd-generate"

status=0
echo "== kd-generate check ($OUT from $GRAPH)"
"$BIN" check --out-dir "$OUT" --generator state-diagram --input "$GRAPH" || status=1

echo "== transition table vs diagrams ($TABLE)"
"$PY" scripts/generate/compare_state_diagram.py --table "$TABLE" \
  --mermaid "$OUT/state-diagram/lighting.mmd" \
  --dot "$OUT/state-diagram/lighting.dot" || status=1

if [ "$status" -eq 0 ]; then
  echo "passed"
else
  echo "FAILED: regenerate with the command in generated/README.md, or fix the graph to match the transition table"
fi
exit "$status"
