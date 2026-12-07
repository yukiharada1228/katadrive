#!/usr/bin/env bash
# Commands of this evidence run (Issue E08-03). Run from the repository root:
#   bash evidence/test/2026-12-08-e08-03-typestate/commands.sh
# Logs go to logs/, reports to out/. Absolute paths of the repository and the
# home directory are replaced by <repo> and <home> in the saved logs
# (evidence/README.md §5).
set -u
E=evidence/test/2026-12-08-e08-03-typestate
REPO="$(pwd)"
mkdir -p "$E/logs" "$E/out"

# 1. The CI checks that cover the workspace (fmt, clippy, test). `test` runs
#    `cargo test --workspace --locked`, which includes the trybuild
#    compile-fail tests of kd-lighting-app (and of kd-lighting-domain).
scripts/ci/check.sh fmt clippy test >"$E/logs/check.out" 2>&1
echo "check exit=$?"
cp target/ci-logs/fmt.log target/ci-logs/clippy.log target/ci-logs/test.log "$E/logs/"

# 2. The compile-fail target alone, with the pinned toolchain (1.97.1) and
#    with the next release installed locally (1.98.0), to see whether the
#    expected messages survive a toolchain update. A separate target
#    directory keeps the two builds apart.
cargo test -p kd-lighting-app --test compile_fail --locked >"$E/logs/compile-fail-1.97.1.log" 2>&1
echo "compile-fail-1.97.1 exit=$?"
CARGO_TARGET_DIR=target/e08-03-rust-1.98.0 cargo +1.98.0 test -p kd-lighting-app --test compile_fail --locked >"$E/logs/compile-fail-1.98.0.log" 2>&1
echo "compile-fail-1.98.0 exit=$?"

# 3. no_std: build the library for a target without std (ADR-0005 §5: select
#    the crate with -p, never --workspace together with the MCU target).
cargo build -p kd-lighting-app --target thumbv7em-none-eabihf --locked >"$E/logs/no-std-build.log" 2>&1
echo "no-std-build exit=$?"
cargo tree -p kd-lighting-app --target thumbv7em-none-eabihf -e features,normal,build --prefix none --locked >"$E/logs/cargo-tree-features-normal-build.out" 2>&1
echo "cargo-tree exit=$?"

# 4. Phrases forbidden in application src/ by ADR-0004 DR-05 (expected: only
#    the `forbid(unsafe_code)` attribute line), and traits (ADR-0005 G3:
#    application defines no trait other than output ports; expected: none).
grep -nE 'std::|alloc::|extern crate|unsafe|static mut|thread_local!|Atomic[A-Z]|UnsafeCell|print!|println!|eprint|dbg!|extern "C"|no_mangle|Instant|SystemTime|cfg\(test\)' \
  examples/cabin-lighting/app/src/*.rs >"$E/logs/dr05-grep.out" 2>&1
echo "dr05-grep exit=$?"
grep -nE '^\s*(pub )?trait |\bdyn\b|macro_rules!' examples/cabin-lighting/app/src/*.rs >"$E/logs/gate-grep.out" 2>&1
echo "gate-grep exit=$? (1 = no match)"

# 5. Deliberate defects: each must make `cargo test -p kd-lighting-app` fail.
python3 "$E/mutants.py" >"$E/out/mutants.md" 2>"$E/logs/mutants.stderr"
echo "mutants exit=$?"

# 6. Comparison with run-time checks (TS-1) and the TS-2 sketches.
python3 "$E/compare.py" target/e08-03-compare >"$E/out/compare.md" 2>"$E/logs/compare.stderr"
echo "compare exit=$?"

# 7. Advisory check of Cargo.lock and the claims check of the documents.
python3 scripts/security/audit.py >"$E/logs/audit.out" 2>&1
echo "audit exit=$?"
python3 scripts/check_claims/check_claims.py >"$E/logs/check-claims.out" 2>&1
echo "check-claims exit=$?"

for f in "$E"/logs/* "$E"/out/*; do
  sed -i.bak "s#${REPO}#<repo>#g; s#${HOME}#<home>#g" "$f" && rm -f "$f.bak"
done
