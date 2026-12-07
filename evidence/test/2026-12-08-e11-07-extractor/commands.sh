#!/usr/bin/env bash
# Evidence run for Issue E11-07 (extractor v0(b)). Run from the repository root:
#   bash evidence/test/2026-12-08-e11-07-extractor/commands.sh
# Logs go to logs/, extraction outputs to out/. Absolute paths in logs are
# replaced by <repo> afterwards.
set -uo pipefail
EV=evidence/test/2026-12-08-e11-07-extractor
L=$EV/logs
O=$EV/out
T=x86_64-unknown-linux-gnu
mkdir -p "$L" "$O"

step() { # name, command...
  local name=$1
  shift
  "$@" >"$L/$name.out" 2>&1
  local rc=$?
  echo "$name exit_code=$rc" | tee -a "$L/summary.txt"
}
: >"$L/summary.txt"

# 1. CI checks (same commands as ci-fmt/ci-clippy/ci-test).
step check scripts/ci/check.sh fmt clippy test

# 2. Acceptance tests of the extractor, with output.
step extract-tests cargo test --locked -p kd-graph --test extract -- --nocapture --test-threads 1

# 3. Stored expected outputs equal the CLI output.
step regenerate-check testdata/extract/code/regenerate.sh --check

# 4. Reference checker (Python) on the expected outputs.
step reference-check python3 scripts/graph/check_graph.py --digest \
  testdata/extract/code/expected/feature-switch.default.graph.json \
  testdata/extract/code/expected/feature-switch.extra.graph.json \
  testdata/extract/code/expected/feature-switch.no-default.graph.json \
  testdata/extract/code/expected/lighting-domain.graph.json \
  testdata/extract/code/expected/limits.graph.json

# 5. Criterion 2 by hand: two CLI runs, byte comparison.
B=target/debug/kd-graph
M=testdata/extract/code/lighting-domain/Cargo.toml
step run1 "$B" extract --manifest-path "$M" --target $T --config-name lighting-host -o "$O/lighting-run1.graph.json"
step run2 "$B" extract --manifest-path "$M" --target $T --config-name lighting-host -o "$O/lighting-run2.graph.json"
step cmp-runs cmp "$O/lighting-run1.graph.json" "$O/lighting-run2.graph.json"

# 6. Criterion 3 by hand: configuration IDs of three feature settings.
F=testdata/extract/code/feature-switch/Cargo.toml
step fs-default "$B" extract --manifest-path "$F" --target $T --config-name fixture -o "$O/fs-default.graph.json"
step fs-extra "$B" extract --manifest-path "$F" --target $T --config-name fixture --features extra -o "$O/fs-extra.graph.json"
step fs-nodefault "$B" extract --manifest-path "$F" --target $T --config-name fixture --no-default-features -o "$O/fs-nodefault.graph.json"
python3 - "$O" >"$L/fs-compare.out" 2>&1 <<'PY'
import json, sys
o = sys.argv[1]
docs = {k: json.load(open(f"{o}/fs-{k}.graph.json")) for k in ("default", "extra", "nodefault")}
for k, d in docs.items():
    ids = sorted(n["id"] for n in d["nodes"] if n["kind"] != "Config")
    print(k, d["configuration"], len(ids))
names = {k: {n["id"] for n in d["nodes"] if n["kind"] != "Config"} for k, d in docs.items()}
print("only in extra vs default:", sorted(names["extra"] - names["default"]))
print("only in default vs extra:", sorted(names["default"] - names["extra"]))
print("only in default vs nodefault:", sorted(names["default"] - names["nodefault"]))
PY
echo "fs-compare exit_code=$?" | tee -a "$L/summary.txt"

# 7. Negative example for criterion 1: rename one variant of the stand-in;
#    the comparison test must fail (expected exit code 101). Restored after.
S=testdata/extract/code/lighting-domain/src/lib.rs
cp "$S" "$O/lib.rs.orig"
sed -i.bak 's/    ActuatorNoResponse,/    ActuatorTimeout,/' "$S" && rm -f "$S.bak"
step negative-sample cargo test --locked -p kd-graph --test extract lighting_code_nodes_match_hand_written_sample
cp "$O/lib.rs.orig" "$S" && rm -f "$O/lib.rs.orig"
git diff --exit-code -- "$S" >/dev/null && echo "restored exit_code=0" | tee -a "$L/summary.txt"

# 8. Negative example for criterion 4: a stored expected output that misses a
#    gap must not match (regenerate --check exit code 1). Restored after.
X=testdata/extract/code/expected/limits.graph.json
cp "$X" "$O/limits.orig"
python3 - "$X" <<'PY'
import json, sys
p = sys.argv[1]
d = json.load(open(p))
d["analysis_gaps"] = [g for g in d["analysis_gaps"] if g["reason"] != "macro_expansion"]
open(p, "w").write(json.dumps(d, ensure_ascii=False, sort_keys=True, indent=2) + "\n")
PY
step negative-gap-dropped testdata/extract/code/regenerate.sh --check
cp "$O/limits.orig" "$X" && rm -f "$O/limits.orig"
git diff --exit-code -- "$X" >/dev/null && echo "restored-expected exit_code=0" | tee -a "$L/summary.txt"

# 9. Baseline B and the real workspace (smoke runs; not acceptance criteria).
step baseline-b "$B" extract --manifest-path benchmarks/rust/Cargo.toml --target $T --config-name baseline-b -o "$O/baseline-b.graph.json"
step workspace "$B" extract --target $T --config-name workspace -o "$O/workspace.graph.json"

# 10. Dependency advisories.
step audit python3 scripts/security/audit.py

# Hide absolute paths.
ROOT="$(pwd)"
for f in "$L"/*.out; do sed -i.bak "s#$ROOT#<repo>#g; s#$HOME#<home>#g" "$f" && rm -f "$f.bak"; done
