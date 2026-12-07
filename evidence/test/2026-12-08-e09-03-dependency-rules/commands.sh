#!/usr/bin/env bash
# Evidence run of Issue E09-03 (ARCH-01, CORE-04, CORE-01).
#
# 1. Runs the CI commands on the repository (positive case).
# 2. For each acceptance criterion, copies the repository to a temporary
#    directory, applies the negative change, lets cargo update Cargo.lock in
#    the copy (as a real PR would), and runs the exact CI command
#    `scripts/ci/check.sh deps` there. Each must fail.
# Absolute paths in the logs are replaced by <repo> and <tmp> (evidence/README.md §5).
#
# Usage: evidence/test/2026-12-08-e09-03-dependency-rules/commands.sh
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
OUT="$ROOT/evidence/test/2026-12-08-e09-03-dependency-rules/logs"
mkdir -p "$OUT"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

scrub() { sed -e "s#/private$TMP#<tmp>#g" -e "s#$ROOT#<repo>#g" -e "s#$TMP#<tmp>#g" -e "s#$(dirname "$TMP")#<tmp>#g"; }

run() { # name, dir, command...
  local name="$1" dir="$2"; shift 2
  (cd "$dir" && "$@") >"$OUT/$name.out" 2>&1
  local code=$?
  scrub <"$OUT/$name.out" >"$OUT/$name.tmp" && mv "$OUT/$name.tmp" "$OUT/$name.out"
  echo "exit_code: $code" >>"$OUT/$name.out"
  echo "$name: exit $code"
}

copy() { # name -> path of a fresh copy
  local d="$TMP/$1"
  mkdir -p "$d"
  rsync -a --exclude target --exclude .git --exclude __pycache__ "$ROOT/" "$d/"
  echo "$d"
}

# 1. positive (the repository itself)
run p0-check-deps "$ROOT" scripts/ci/check.sh deps
run selftest "$ROOT" scripts/ci/check.sh deps-selftest
run fmt-clippy-test "$ROOT" scripts/ci/check.sh fmt clippy test
# E10-01 checks that share scripts/ci/check.sh with this Issue (after the rebase onto develop)
run no-std-checks "$ROOT" scripts/ci/check.sh no-std no-std-selftest

# 2. AC1: std dependency in the domain
D="$(copy ac1-std)"
cat >>"$D/examples/cabin-lighting/domain/src/lib.rs" <<'EOF'

extern crate std;
/// negative case of E09-03 AC1
pub fn now() -> std::time::Instant {
    std::time::Instant::now()
}
EOF
run ac1-std-check-deps "$D" scripts/ci/check.sh deps
run ac1-std-mcu-build "$D" cargo build -p kd-lighting-domain --target thumbv7em-none-eabihf --locked

# 2b. AC1 variant: a dependency that enables the std feature
D="$(copy ac1-std-feature)"
perl -pi -e 's/^\[dependencies\]$/[dependencies]\nunicode-normalization = "0.1.26"/' "$D/examples/cabin-lighting/domain/Cargo.toml"
(cd "$D" && cargo metadata --format-version 1 >/dev/null 2>&1)  # update Cargo.lock in the copy
run ac1-std-feature-check-deps "$D" scripts/ci/check.sh deps

# 3. AC2: domain refers to the platform crate (composition root)
D="$(copy ac2-platform)"
perl -pi -e 's#^\[dependencies\]$#[dependencies]\nkd-lighting-host = { path = "../host" }#' "$D/examples/cabin-lighting/domain/Cargo.toml"
(cd "$D" && cargo metadata --format-version 1 >/dev/null 2>&1)
run ac2-platform-check-deps "$D" scripts/ci/check.sh deps

# 4. AC3: host tool crate in the dependencies of a target crate
D="$(copy ac3-host-tool)"
perl -pi -e 's#^\[dependencies\]$#[dependencies]\nkd-graph = { path = "../../../tools/graph" }#' "$D/examples/cabin-lighting/domain/Cargo.toml"
(cd "$D" && cargo metadata --format-version 1 >/dev/null 2>&1)
run ac3-host-tool-check-deps "$D" scripts/ci/check.sh deps

# 4b. AC3 without updating Cargo.lock: --locked makes the CI command fail too
D="$(copy ac3-host-tool-stale-lock)"
perl -pi -e 's#^\[dependencies\]$#[dependencies]\nkd-graph = { path = "../../../tools/graph" }#' "$D/examples/cabin-lighting/domain/Cargo.toml"
run ac3-stale-lock-check-deps "$D" scripts/ci/check.sh deps
