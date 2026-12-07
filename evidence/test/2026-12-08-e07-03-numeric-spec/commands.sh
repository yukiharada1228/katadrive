#!/usr/bin/env bash
# Commands of this evidence run (Issue E07-03). Run from the repository root
# on a clean work tree:
#   bash evidence/test/2026-12-08-e07-03-numeric-spec/commands.sh
# Logs go to logs/. Absolute paths of the repository and the home directory
# are replaced by <repo> and <home> in the saved logs (evidence/README.md §5).
# Steps 6-8 plant a defect in a tracked file, run a check that must fail and
# restore the file with `git checkout --`.
set -u
E=evidence/test/2026-12-08-e07-03-numeric-spec
REPO="$(pwd)"
mkdir -p "$E/logs"

# 1. The workspace CI checks (fmt, clippy with the numeric lints, test with the
#    boundary tests, golden comparison and compile-fail tests).
scripts/ci/check.sh fmt clippy test >"$E/logs/check.out" 2>&1
echo "check exit=$?"
cp target/ci-logs/fmt.log target/ci-logs/clippy.log target/ci-logs/test.log "$E/logs/"

# 2-5. The steps of .github/workflows/numeric-spec.yml, in the same order.
python3 scripts/domain/check_numeric_spec.py >"$E/logs/check-numeric-spec.out" 2>&1
echo "check-numeric-spec exit=$?"
python3 -m unittest discover -s scripts/domain -p 'test_*.py' -v >"$E/logs/checker-selftest.out" 2>&1
echo "checker-selftest exit=$?"
python3 scripts/domain/check_numeric_lints.py >"$E/logs/check-numeric-lints.out" 2>&1
echo "check-numeric-lints exit=$?"
scripts/domain/numeric_golden.sh --check >"$E/logs/numeric-golden-check.out" 2>&1
echo "numeric-golden-check exit=$?"

# 6. Negative case of the CI clippy command itself: an `as` cast and an
#    unchecked `+` in kd-lighting-domain must make `scripts/ci/check.sh clippy`
#    (the command of ci-clippy.yml) fail.
cat >>examples/cabin-lighting/domain/src/value.rs <<'EOF'

/// Planted defect (E07-03 evidence): `as` cast and unchecked `+`.
pub fn planted_defect(raw: u32) -> u8 {
    (raw as u8) + 1
}
EOF
scripts/ci/check.sh clippy >"$E/logs/negative-ci-clippy.out" 2>&1
echo "negative-ci-clippy exit=$? (expected non-zero)"
cp target/ci-logs/clippy.log "$E/logs/negative-ci-clippy.log"
git checkout -- examples/cabin-lighting/domain/src/value.rs

# 7. Golden detects a numeric defect in the domain: span 60 -> 61.
sed -i.bak 's/pub const SPAN_PERCENT: u16 = 60;/pub const SPAN_PERCENT: u16 = 61;/' examples/cabin-lighting/domain/src/value.rs
rm -f examples/cabin-lighting/domain/src/value.rs.bak
cargo test -p kd-lighting-domain --locked --test numeric_golden >"$E/logs/negative-golden-domain.out" 2>&1
echo "negative-golden-domain exit=$? (expected non-zero)"
git checkout -- examples/cabin-lighting/domain/src/value.rs

# 8. Golden detects a time defect in the application: >= becomes >.
sed -i.bak 's/self.0 >= deadline.0/self.0 > deadline.0/' examples/cabin-lighting/app/src/time.rs
rm -f examples/cabin-lighting/app/src/time.rs.bak
cargo test -p kd-lighting-app --locked --test time_golden >"$E/logs/negative-golden-app.out" 2>&1
echo "negative-golden-app exit=$? (expected non-zero)"
git checkout -- examples/cabin-lighting/app/src/time.rs

# 9. no_std builds of both core crates for the MCU target (ADR-0005 §5: -p,
#    never --workspace together with the MCU target).
cargo build -p kd-lighting-domain -p kd-lighting-app --target thumbv7em-none-eabihf --locked >"$E/logs/no-std-build.log" 2>&1
echo "no-std-build exit=$?"

# 10. ADR-0004 DR-05 phrases in src/ of both crates (expected: only the
#     forbid(unsafe_code) attribute lines).
grep -nE 'std::|alloc::|extern crate|unsafe|static mut|thread_local!|Atomic[A-Z]|UnsafeCell|print!|println!|eprint|dbg!|extern "C"|no_mangle|Instant|SystemTime|cfg\(test\)' \
  examples/cabin-lighting/domain/src/*.rs examples/cabin-lighting/app/src/*.rs >"$E/logs/dr05-grep.out" 2>&1
echo "dr05-grep exit=$?"

# 11. Repository checks touched by the change.
python3 scripts/check_claims/check_claims.py >"$E/logs/check-claims.out" 2>&1
echo "check-claims exit=$?"
python3 scripts/security/check_action_pins.py >"$E/logs/check-action-pins.out" 2>&1
echo "check-action-pins exit=$?"
python3 scripts/requirements/check_lighting_spec.py >"$E/logs/check-lighting-spec.out" 2>&1
echo "check-lighting-spec exit=$?"
git status --short >"$E/logs/git-status-after.out" 2>&1
echo "git-status-after exit=$?"

for f in "$E"/logs/*; do
  sed -i.bak "s#${REPO}#<repo>#g; s#${HOME}#<home>#g" "$f" && rm -f "$f.bak"
done
