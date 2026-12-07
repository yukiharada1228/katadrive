#!/usr/bin/env bash
# Run the CI checks locally or in GitHub Actions (Issue E04-05, OPS-01, VFY-01).
#
# The CI workflows (.github/workflows/ci-*.yml) call this script with exactly
# one check name, so a local run executes the same commands as CI.
#
# Usage (from anywhere inside the repository):
#   scripts/ci/check.sh all                 # every check, in CI order
#   scripts/ci/check.sh fmt clippy          # selected checks
#   scripts/ci/check.sh --list              # print the commands without running
#
# Results per check: passed / failed / not_run. A check whose prerequisite
# tool is missing is reported as not_run (never as passed), and the script
# exits non-zero unless every requested check passed.
# Logs: target/ci-logs/<check>.log (git-ignored).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT" || exit 2

ALL_CHECKS=(fmt clippy test c-harness harness baseline-rust no-std no-std-selftest deps deps-selftest)
LOG_DIR="target/ci-logs"

# The command of each check. Keep these in one place: CI runs them via this script.
command_of() {
  case "$1" in
    fmt) echo "cargo fmt --all --check" ;;
    clippy) echo "cargo clippy --workspace --all-targets --locked -- -D warnings" ;;
    test) echo "cargo test --workspace --locked" ;;
    c-harness) echo "make -C tools/harness/c CC=${CC:-cc} test" ;;
    # Scenario runner self-test with the C and Rust dummy adapters (E05-01).
    harness) echo "CC=${CC:-cc} tools/harness/selftest.sh" ;;
    # Baseline B (ordinary Rust, independent workspace; E05-03).
    baseline-rust) echo "benchmarks/rust/check.sh" ;;
    # no_std / no-allocator build of the target-side crates for the MCU
    # target, dependency lists, feature combinations (E10-01, CORE-01).
    no-std) echo "python3 scripts/no-std/check.py --out target/ci-logs/no-std" ;;
    # Negative examples of the no-std check must fail (E10-01).
    no-std-selftest) echo "python3 scripts/no-std/selftest.py" ;;
    # Forbidden dependency check (ADR-0004 DR-*, ADR-0005 HS-*; E09-03).
    deps) echo "python3 scripts/deps/check_deps.py" ;;
    # Negative cases of the dependency check on a copy of the workspace (E09-03).
    deps-selftest) echo "python3 -m unittest discover -s scripts/deps/tests -v" ;;
    *) return 1 ;;
  esac
}

# Prerequisite tools of each check (missing => not_run).
tools_of() {
  case "$1" in
    fmt) echo "cargo rustfmt" ;;
    clippy) echo "cargo cargo-clippy" ;;
    test) echo "cargo rustc" ;;
    c-harness) echo "make ${CC:-cc}" ;;
    harness) echo "cargo rustc make ${CC:-cc} python3" ;;
    baseline-rust) echo "cargo rustc rustup" ;;
    no-std | no-std-selftest) echo "cargo rustc rustup python3 git" ;;
    deps | deps-selftest) echo "cargo rustc python3" ;;
  esac
}

versions_of() {
  case "$1" in
    fmt) rustc --version; cargo --version; rustfmt --version ;;
    clippy) rustc --version; cargo --version; cargo clippy --version ;;
    test) rustc --version; cargo --version ;;
    c-harness) make --version | head -n 1; "${CC:-cc}" --version | head -n 1 ;;
    harness) rustc --version; cargo --version; make --version | head -n 1; "${CC:-cc}" --version | head -n 1; python3 --version ;;
    baseline-rust) rustc --version; cargo --version; rustup --version 2>/dev/null | head -n 1 ;;
    no-std | no-std-selftest) rustc --version; cargo --version; rustup --version 2>/dev/null | head -n 1; python3 --version ;;
    deps | deps-selftest) rustc --version; cargo --version; python3 --version ;;
  esac
}

usage() {
  sed -n '2,16p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

if [ "$#" -eq 0 ]; then
  usage
  exit 2
fi

if [ "$1" = "--list" ]; then
  for c in "${ALL_CHECKS[@]}"; do printf '%-10s %s\n' "$c" "$(command_of "$c")"; done
  exit 0
fi

REQUESTED=()
for arg in "$@"; do
  if [ "$arg" = "all" ]; then
    REQUESTED+=("${ALL_CHECKS[@]}")
  elif command_of "$arg" >/dev/null; then
    REQUESTED+=("$arg")
  else
    echo "check.sh: unknown check '$arg' (known: ${ALL_CHECKS[*]} all)" >&2
    exit 2
  fi
done

mkdir -p "$LOG_DIR"
RESULTS=()
overall=0

for c in "${REQUESTED[@]}"; do
  log="$LOG_DIR/$c.log"
  cmd="$(command_of "$c")"
  missing=""
  for t in $(tools_of "$c"); do
    command -v "$t" >/dev/null 2>&1 || missing="$missing $t"
  done
  {
    echo "== check: $c"
    echo "== command: $cmd"
    echo "== commit: $(git rev-parse HEAD 2>/dev/null || echo unknown)"
    echo "== date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "== os: $(uname -sm)"
  } >"$log"
  if [ -n "$missing" ]; then
    echo "== result: not_run (missing tools:$missing)" >>"$log"
    echo "[$c] not_run: missing tools:$missing" >&2
    RESULTS+=("$c|not_run")
    overall=1
    continue
  fi
  echo "== tool versions:" >>"$log"
  versions_of "$c" >>"$log" 2>&1
  echo "[$c] $cmd"
  # shellcheck disable=SC2086 # the command string is a fixed literal above
  bash -c "$cmd" 2>&1 | tee -a "$log"
  status=${PIPESTATUS[0]}
  if [ "$status" -eq 0 ]; then
    RESULTS+=("$c|passed")
  else
    RESULTS+=("$c|failed")
    overall=1
  fi
  echo "== exit_code: $status" >>"$log"
done

echo
echo "| check | result | log |"
echo "|---|---|---|"
for r in "${RESULTS[@]}"; do
  echo "| ${r%%|*} | ${r##*|} | $LOG_DIR/${r%%|*}.log |"
done
exit "$overall"
