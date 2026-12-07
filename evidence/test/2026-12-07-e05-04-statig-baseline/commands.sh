#!/usr/bin/env bash
# Commands of this evidence run (Issue E05-04). Run from the repository root:
#   sh evidence/test/2026-12-07-e05-04-statig-baseline/commands.sh
# Logs go to logs/, outputs to out/. Absolute paths are replaced by <worktree>
# and <home> (evidence/README.md §5).
set -u
ROOT="$(git rev-parse --show-toplevel)"
EV="$ROOT/evidence/test/2026-12-07-e05-04-statig-baseline"
cd "$ROOT" || exit 2
anon() { sed -e "s#$ROOT#<worktree>#g" -e "s#$HOME#<home>#g"; }
rc() { echo "exit_code=$1" ; }

# 1. Baseline checks from a clean build (fmt, clippy, test, thumbv7em build, golden).
cargo clean --manifest-path benchmarks/statig/Cargo.toml >/dev/null 2>&1
benchmarks/statig/ci.sh "$EV/out/harness-golden.json" >"$EV/logs/ci.raw" 2>&1; s=$?
{ anon <"$EV/logs/ci.raw"; rc $s; } >"$EV/logs/ci.log"; rm "$EV/logs/ci.raw"
# The JSON report records the adapter path; anonymise it as well.
anon <"$EV/out/harness-golden.json" >"$EV/out/harness-golden.json.tmp" && mv "$EV/out/harness-golden.json.tmp" "$EV/out/harness-golden.json"

# 2. The KataDrive workspace checks are unaffected (benchmarks/ is excluded).
scripts/ci/check.sh fmt clippy test >"$EV/logs/root-checks.raw" 2>&1; s=$?
{ anon <"$EV/logs/root-checks.raw"; rc $s; } >"$EV/logs/root-checks.log"; rm "$EV/logs/root-checks.raw"

# 3. Deliberate defects (mutants).
python3 "$EV/mutants.py" >"$EV/logs/mutants.raw" 2>&1; s=$?
{ anon <"$EV/logs/mutants.raw"; rc $s; } >"$EV/logs/mutants.log"; rm "$EV/logs/mutants.raw"

# 4. compile_fail doctests fail for the intended reasons.
python3 "$EV/compile_fail_reasons.py" >"$EV/logs/compile-fail-reasons.raw" 2>&1; s=$?
{ anon <"$EV/logs/compile-fail-reasons.raw"; rc $s; } >"$EV/logs/compile-fail-reasons.log"; rm "$EV/logs/compile-fail-reasons.raw"

# 5. Advisory check of the baseline lockfile.
python3 scripts/security/audit.py --lockfile benchmarks/statig/Cargo.lock --log "$EV/logs/audit.raw" >/dev/null 2>&1; s=$?
{ anon <"$EV/logs/audit.raw"; rc $s; } >"$EV/logs/audit.log"; rm "$EV/logs/audit.raw"

# 6. Dependency versions and licenses, line counts, macro future-incompat report.
cargo tree --manifest-path benchmarks/statig/Cargo.toml --locked -e normal 2>&1 | anon >"$EV/out/cargo-tree-normal.txt"
python3 "$EV/loc.py" >"$EV/out/loc.txt"
(cd benchmarks/statig && cargo report future-incompatibilities 2>&1 | anon) >"$EV/logs/future-incompat.log"

# 7. statig before_transition argument order (L-09), in a scratch crate outside
#    the repository: copy raw/hook-order-check.rs to <tmp>/src/main.rs with a
#    Cargo.toml depending on statig = "=0.4.1", then `cargo run`.
TMP="$(mktemp -d)"
mkdir -p "$TMP/src"
cp "$EV/raw/hook-order-check.rs" "$TMP/src/main.rs"
printf '[package]\nname = "hookcheck"\nversion = "0.0.0"\nedition = "2021"\n\n[workspace]\n\n[dependencies]\nstatig = "=0.4.1"\n' >"$TMP/Cargo.toml"
(cd "$TMP" && rustc --version && cargo run -q 2>/dev/null) >"$EV/logs/hook-order.log" 2>&1
rm -rf "$TMP"
