#!/usr/bin/env bash
# Commands of this evidence run (Issue E05-03). Run from the repository root:
#   bash evidence/test/2026-12-07-e05-03-baseline-b/commands.sh <source commit SHA>
# Logs go to logs/, reports to out/. Absolute paths of the repository are
# replaced by <repo> in the saved logs (evidence/README.md §5).
set -u
E=evidence/test/2026-12-07-e05-03-baseline-b
COMMIT="$1"
REPO="$(pwd)"
mkdir -p "$E/logs" "$E/out"

# 1. Every CI check, including the new baseline-rust check, from a clean
#    build of the baseline (same entry point as CI).
rm -rf benchmarks/rust/target
SOURCE_COMMIT="$COMMIT" CC=gcc scripts/ci/check.sh all >"$E/logs/check-all.out" 2>&1
echo "check-all exit=$?"
cp target/ci-logs/*.log "$E/logs/"
cp target/ci-logs/baseline-rust-golden.json "$E/out/golden.json"

# 2. Deliberate defects and the negative cases of check.sh step 5.
python3 "$E/mutants.py" >"$E/out/mutants.md" 2>"$E/logs/mutants.stderr"
echo "mutants exit=$?"

# 3. Advisory check of the baseline's Cargo.lock (dev-dependencies only).
python3 scripts/security/audit.py --lockfile benchmarks/rust/Cargo.lock >"$E/logs/audit.out" 2>&1
echo "audit exit=$?"

# 4. The effort record (raw/effort-record.json) was written after this script
#    and validated separately (record.md, logs/effort-record-validate.out).

# Remove absolute paths from the saved logs.
for f in "$E"/logs/* "$E"/out/*; do
  sed -i.bak "s#${REPO}#<repo>#g; s#${HOME}#<home>#g" "$f" && rm -f "$f.bak"
done
