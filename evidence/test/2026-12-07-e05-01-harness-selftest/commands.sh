#!/usr/bin/env bash
# Commands of this evidence run (Issue E05-01). Run from the repository root:
#   sh evidence/test/2026-12-07-e05-01-harness-selftest/commands.sh <source commit SHA>
# Step 1 (`CC=gcc scripts/ci/check.sh all`) was run before this script, on the
# clean tree; its logs were copied to logs/ (check-all.out, <check>.log).
set -u
E=evidence/test/2026-12-07-e05-01-harness-selftest
COMMIT="$1"
mkdir -p "$E/logs" "$E/out"

# Reports written by tools/harness/selftest.sh during step 1.
cp target/harness-selftest/*.json "$E/out/"

# Text reports: same command for the C and the Rust dummy adapters.
for lang in c rust; do
  if [ "$lang" = c ]; then a=target/c-harness/dummy_adapter; else a=target/debug/kd-harness-dummy; fi
  ./target/debug/kd-harness run --golden tools/harness/tests/fixtures/toy --source-commit "$COMMIT" \
    -- "$a" --bug wrap >"$E/logs/$lang-bug-wrap.txt"
  echo "$lang-bug-wrap exit=$?"
  ./target/debug/kd-harness run --golden testdata/golden --max-diffs 3 --source-commit "$COMMIT" \
    -- "$a" >"$E/logs/$lang-golden.txt"
  echo "$lang-golden exit=$?"
done

# Negative: no C compiler -> the harness check is not_run and fails.
CC=no-such-cc scripts/ci/check.sh harness >"$E/logs/negative-no-cc.out" 2>&1
echo "negative-no-cc exit=$?"

# Negative: the report checker rejects a tampered report (first difference changed).
T="target/harness-selftest-tampered"
rm -rf "$T"
cp -R target/harness-selftest "$T"
python3 - "$T/c-bug-wrap.json" <<'EOF'
import json, sys
p = sys.argv[1]
r = json.load(open(p))
for s in r["scenarios"]:
    if s["scenario_id"] == "TOY-02":
        s["steps"][0]["diffs"][0]["actual"] = 1
json.dump(r, open(p, "w"))
EOF
python3 tools/harness/check_selftest.py "$T" testdata/golden >"$E/logs/negative-tampered-report.out" 2>&1
echo "negative-tampered-report exit=$?"
