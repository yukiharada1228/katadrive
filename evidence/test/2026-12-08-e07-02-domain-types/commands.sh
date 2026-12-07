#!/usr/bin/env bash
# Commands of this evidence run (Issue E07-02). Run from the repository root:
#   bash evidence/test/2026-12-08-e07-02-domain-types/commands.sh
# Logs go to logs/, reports to out/. Absolute paths of the repository and the
# home directory are replaced by <repo> and <home> in the saved logs
# (evidence/README.md §5).
set -u
E=evidence/test/2026-12-08-e07-02-domain-types
REPO="$(pwd)"
mkdir -p "$E/logs" "$E/out"

# 1. The CI checks that cover the workspace (fmt, clippy, test). `test` runs
#    `cargo test --workspace --locked`, which includes the trybuild
#    compile-fail tests of kd-lighting-domain.
scripts/ci/check.sh fmt clippy test >"$E/logs/check.out" 2>&1
echo "check exit=$?"
cp target/ci-logs/fmt.log target/ci-logs/clippy.log target/ci-logs/test.log "$E/logs/"

# 2. no_std: build the library for a target without std (ADR-0005 §5: select
#    the crate with -p, never --workspace together with the MCU target).
cargo build -p kd-lighting-domain --target thumbv7em-none-eabihf --locked >"$E/logs/no-std-build.log" 2>&1
echo "no-std-build exit=$?"

# 3. Normal and build dependencies of the crate for the MCU target (expected:
#    the crate itself only), and its features (expected: no std/alloc).
cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e normal,build --prefix none --locked >"$E/logs/cargo-tree-normal-build.out" 2>&1
echo "cargo-tree exit=$?"
cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e features,normal,build --prefix none --locked >"$E/logs/cargo-tree-features-normal-build.out" 2>&1
echo "cargo-tree-features-normal-build exit=$?"
# The exact command of ADR-0005 HS-4 (`-e features` alone). It also follows
# dev-dependency edges, so trybuild's dependencies appear here (recorded as a
# finding for E09-03, not as a violation of this crate).
cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e features --prefix none --locked >"$E/logs/cargo-tree-features-hs4.out" 2>&1
echo "cargo-tree-features-hs4 exit=$?"

# 4. Phrases forbidden in domain src/ by ADR-0004 DR-05 (expected: only the
#    `forbid(unsafe_code)` attribute line).
grep -nE 'std::|alloc::|extern crate|unsafe|static mut|thread_local!|Atomic[A-Z]|UnsafeCell|print!|println!|eprint|dbg!|extern "C"|no_mangle|Instant|SystemTime|cfg\(test\)' \
  examples/cabin-lighting/domain/src/*.rs >"$E/logs/dr05-grep.out" 2>&1
echo "dr05-grep exit=$?"

# 5. Deliberate defects: each must make `cargo test -p kd-lighting-domain` fail.
python3 "$E/mutants.py" >"$E/out/mutants.md" 2>"$E/logs/mutants.stderr"
echo "mutants exit=$?"

# 6. Advisory check of the workspace Cargo.lock (trybuild and its
#    dependencies were added).
python3 scripts/security/audit.py >"$E/logs/audit.out" 2>&1
echo "audit exit=$?"

# 7. Claims check of the documents.
python3 scripts/check_claims/check_claims.py >"$E/logs/check-claims.out" 2>&1
echo "check-claims exit=$?"

# The effort record (raw/effort-record.json) is written after this script and
# validated separately (record.md, logs/effort-record-validate.out).

for f in "$E"/logs/* "$E"/out/*; do
  sed -i.bak "s#${REPO}#<repo>#g; s#${HOME}#<home>#g" "$f" && rm -f "$f.bak"
done
