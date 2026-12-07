#!/usr/bin/env bash
# Determinism check of the graph core (Issue E11-03, requirement ID GRF-01).
#
# For each input graph, `kd-graph normalize` is run in two different working
# directories: directory A gets the file as stored, directory B a copy whose
# arrays and object keys are shuffled and whose formatting is compact (same
# content, different production order). The runs are repeated in the reverse
# order. All outputs must be byte-identical to each other and to the stored
# canonical file, must re-serialize identically with the Python reference
# (`json.dumps(..., ensure_ascii=False, sort_keys=True, indent=2) + "\n"`,
# docs/architecture/graph.md §8), and must not contain the scratch directory,
# the repository path, $HOME, $USER or an ISO-8601 time stamp.
#
# Usage: scripts/graph/determinism.sh [INPUT...]   (exit 0 = identical, 1 = differs)
#   Without arguments the three stored canonical graphs below are used.
# Requires: cargo (rust-toolchain.toml), python3 (standard library only).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

INPUTS=(
  testdata/graph/lighting-sample.json
  testdata/graph/schema-cases/valid-all-kinds.json
  testdata/graph/core-cases/valid-cycles.json
)
if [ "$#" -gt 0 ]; then
  INPUTS=("$@") # repository-relative paths (used for negative runs)
fi

cargo build --locked --quiet -p kd-graph
BIN="$ROOT/target/debug/kd-graph"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
A="$WORK/dir-a"
B="$WORK/another-dir-b"

SHUFFLE='
import json, random, sys
src, dst, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
rng = random.Random(seed)
def walk(o):
    if isinstance(o, dict):
        items = [(k, walk(v)) for k, v in o.items()]
        rng.shuffle(items)
        return dict(items)
    if isinstance(o, list):
        return [walk(v) for v in o]
    return o
doc = json.load(open(src, encoding="utf-8"))
for key in ("extractors", "nodes", "edges", "analysis_gaps"):
    rng.shuffle(doc[key])
for e in doc["edges"]:
    rng.shuffle(e["evidence"])
with open(dst, "w", encoding="utf-8") as f:
    f.write(json.dumps(walk(doc), ensure_ascii=False, separators=(",", ":")))
'

PY_CANONICAL='
import json, sys
raw = open(sys.argv[1], "rb").read()
again = (json.dumps(json.loads(raw), ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode("utf-8")
sys.exit(0 if again == raw else 1)
'

status=0
fail() {
  echo "FAIL: $*"
  status=1
}

for input in "${INPUTS[@]}"; do
  rm -rf "$A" "$B"
  mkdir -p "$A" "$B"
  cp "$input" "$A/in.json"
  python3 -I -c "$SHUFFLE" "$input" "$B/in.json" 20261207
  if cmp -s "$A/in.json" "$B/in.json"; then
    fail "$input: shuffled copy is identical to the input (shuffle did nothing)"
  fi

  # Order 1: A then B. Order 2: B then A.
  (cd "$A" && "$BIN" normalize in.json -o out1.json)
  (cd "$B" && "$BIN" normalize in.json -o out1.json)
  (cd "$B" && "$BIN" normalize in.json -o out2.json)
  (cd "$A" && "$BIN" normalize "$A/in.json" -o out2.json)

  for out in "$A/out1.json" "$B/out1.json" "$B/out2.json" "$A/out2.json"; do
    cmp -s "$out" "$A/out1.json" || fail "$input: ${out#"$WORK"/} differs from dir-a/out1.json"
  done
  cmp -s "$A/out1.json" "$input" || fail "$input: output differs from the stored canonical file"
  python3 -I -c "$PY_CANONICAL" "$A/out1.json" || fail "$input: Python reference serialization differs"

  for needle in "$WORK" "$ROOT" "${HOME:-}" "${USER:-}"; do
    if [ "${#needle}" -ge 3 ] && grep -qF -- "$needle" "$A/out1.json"; then
      fail "$input: output contains '$needle'"
    fi
  done
  if grep -qE '[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}' "$A/out1.json"; then
    fail "$input: output contains a time stamp"
  fi

  printf '%s  %s  (shuffled input %s)\n' \
    "$("$BIN" digest "$A/out1.json" | cut -d' ' -f1)" "$input" \
    "$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest()[:16])' "$B/in.json")"
done

if [ "$status" -eq 0 ]; then
  echo "result: passed (${#INPUTS[@]} inputs, 2 working directories, 2 run orders, byte-identical)"
else
  echo "result: failed"
fi
exit "$status"
