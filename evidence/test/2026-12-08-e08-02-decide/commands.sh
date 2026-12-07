#!/usr/bin/env bash
# Commands of this evidence run (Issue E08-02). Run from the repository root:
#   bash evidence/test/2026-12-08-e08-02-decide/commands.sh
# Logs go to logs/, reports to out/. Absolute paths of the repository and the
# home directory are replaced by <repo> and <home> in the saved logs
# (evidence/README.md §5).
set -u
E=evidence/test/2026-12-08-e08-02-decide
REPO="$(pwd)"
mkdir -p "$E/logs" "$E/out"

# 1. The CI checks that cover the workspace (fmt, clippy, test) and the
#    no_std target check of E10-01 (NS-1..NS-5; the new dev-dependencies must
#    not reach the target build). clippy runs with -D warnings and the
#    crate's [lints.clippy] (wildcard arms denied); test runs the golden,
#    property, purity and decision tests.
scripts/ci/check.sh fmt clippy test no-std >"$E/logs/check.out" 2>&1
echo "check exit=$?"
cp target/ci-logs/fmt.log target/ci-logs/clippy.log target/ci-logs/test.log target/ci-logs/no-std.log "$E/logs/"

# 2. The golden oracle with per-scenario output (13 scenarios, 180 steps).
cargo test -p kd-lighting-domain --locked --test golden -- --nocapture >"$E/logs/golden.log" 2>&1
echo "golden exit=$?"

# 3. Property tests (2048 cases per property).
cargo test -p kd-lighting-domain --locked --test properties >"$E/logs/properties.log" 2>&1
echo "properties exit=$?"

# 4. no_std: build the library for a target without std (ADR-0005 §5).
cargo build -p kd-lighting-domain --target thumbv7em-none-eabihf --locked >"$E/logs/no-std-build.log" 2>&1
echo "no-std-build exit=$?"

# 5. Normal and build dependencies for the MCU target (expected: the crate
#    itself only; proptest/serde_json/trybuild are dev-dependencies).
cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e normal,build --prefix none --locked >"$E/logs/cargo-tree-normal-build.out" 2>&1
echo "cargo-tree exit=$?"

# 6. Phrases forbidden in domain src/ by ADR-0004 DR-05 (expected: only the
#    `forbid(unsafe_code)` attribute line and comment lines).
grep -nE 'std::|alloc::|extern crate|unsafe|static mut|thread_local!|Atomic[A-Z]|UnsafeCell|print!|println!|eprint|dbg!|extern "C"|no_mangle|Instant|SystemTime|cfg\(test\)' \
  examples/cabin-lighting/domain/src/*.rs >"$E/logs/dr05-grep.out" 2>&1
echo "dr05-grep exit=$?"

# 7. Wildcard arms in src/ (expected: none in decide.rs/decision.rs).
grep -n '_ =>' examples/cabin-lighting/domain/src/*.rs >"$E/logs/wildcard-grep.out" 2>&1
echo "wildcard-grep exit=$?"

# 8. Negative examples of the no-wildcard lint: each inserted `_ =>` arm must
#    make clippy fail; the unmodified file must pass.
python3 "$E/wildcard_negative.py" >"$E/out/wildcard-negative.md" 2>"$E/logs/wildcard-negative.stderr"
echo "wildcard-negative exit=$?"

# 9. Deliberate defects in the transition rules: each must make the golden or
#    property tests fail.
python3 "$E/mutants.py" >"$E/out/mutants.md" 2>"$E/logs/mutants.stderr"
echo "mutants exit=$?"

# 10. Advisory check of the workspace Cargo.lock (proptest and its
#     dependencies were added).
python3 scripts/security/audit.py >"$E/logs/audit.out" 2>&1
echo "audit exit=$?"

# 11. Claims check of the documents.
python3 scripts/check_claims/check_claims.py >"$E/logs/check-claims.out" 2>&1
echo "check-claims exit=$?"

for f in "$E"/logs/* "$E"/out/*; do
  sed -i.bak "s#${REPO}#<repo>#g; s#${HOME}#<home>#g" "$f" && rm -f "$f.bak"
done
