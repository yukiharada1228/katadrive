#!/usr/bin/env bash
# Fixture, determinism and schema check of the impact engine (Issue E12-03, IMP-01, EVD-01).
#
# 1. The engine-case inputs are what tools/impact/scripts/make_engine_inputs.py generates.
# 2. For every case of testdata/impact/engine-cases/cases.json, `kd-impact analyze` is run in two
#    different working directories and in two run orders. The four outputs must be byte-identical
#    and equal to the stored expected output (expected/<case>.json), and must not contain the
#    scratch directory, the repository path, $HOME, $USER or a time stamp.
# 3. Every expected output passes tools/impact/scripts/check_impact.py (JSON Schema impact-v0 and
#    the rules the schema cannot express, including one valid evidence path per impacted node),
#    and the checker rejects broken copies (tools/impact/scripts/test_check_impact.py).
#
# Usage: tools/impact/check.sh            # check (exit 0 = passed, 1 = failed)
#        tools/impact/check.sh --update   # rewrite expected/*.json from the current engine
# Requires: cargo (rust-toolchain.toml), python3 with jsonschema (scripts/graph/requirements.txt).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
PY="${PYTHON:-python3}"
UPDATE=0
if [ "${1:-}" = "--update" ]; then UPDATE=1; fi

cargo build --locked --quiet -p kd-impact
BIN="$ROOT/target/debug/kd-impact"

status=0
fail() {
  echo "FAIL: $*"
  status=1
}

"$PY" tools/impact/scripts/make_engine_inputs.py --check || fail "engine-case inputs differ from the generator"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
A="$WORK/dir-a"
B="$WORK/another-dir-b"
mkdir -p "$A" "$B" testdata/impact/engine-cases/expected

n=0
while IFS=$'\t' read -r name base head bc hc expected; do
  n=$((n + 1))
  run() { # run DIR OUT
    (cd "$1" && "$BIN" analyze --base "$ROOT/$base" --head "$ROOT/$head" \
      --base-commit "$bc" --head-commit "$hc" -o "$2") || [ "$?" -eq 2 ]
  }
  run "$A" "$A/$name.1.json"
  run "$B" "$B/$name.1.json"
  run "$B" "$B/$name.2.json"
  run "$A" "$A/$name.2.json"
  for out in "$B/$name.1.json" "$B/$name.2.json" "$A/$name.2.json"; do
    cmp -s "$out" "$A/$name.1.json" || fail "$name: ${out#"$WORK"/} differs from dir-a/$name.1.json"
  done
  for needle in "$WORK" "$ROOT" "${HOME:-}" "${USER:-}"; do
    if [ "${#needle}" -ge 3 ] && grep -qF -- "$needle" "$A/$name.1.json"; then
      fail "$name: output contains '$needle'"
    fi
  done
  if grep -qE '[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}' "$A/$name.1.json"; then
    fail "$name: output contains a time stamp"
  fi
  if [ "$UPDATE" -eq 1 ]; then
    cp "$A/$name.1.json" "$expected"
  elif ! cmp -s "$A/$name.1.json" "$expected"; then
    fail "$name: output differs from $expected"
  fi
done < <("$PY" -I -c '
import json, sys
for c in json.load(open(sys.argv[1], encoding="utf-8"))["cases"]:
    print("\t".join([c["name"], c["base"], c["head"], c["base_commit"], c["head_commit"], c["expected"]]))
' testdata/impact/engine-cases/cases.json)

[ "$n" -gt 0 ] || fail "no cases"
"$PY" tools/impact/scripts/check_impact.py --cases || fail "check_impact.py"
"$PY" -m unittest discover -s tools/impact/scripts -p 'test_*.py' || fail "check_impact.py self-test"

if [ "$status" -eq 0 ]; then
  echo "result: passed ($n cases, 2 working directories, 2 run orders, byte-identical, schema and path rules)"
else
  echo "result: failed"
fi
exit "$status"
