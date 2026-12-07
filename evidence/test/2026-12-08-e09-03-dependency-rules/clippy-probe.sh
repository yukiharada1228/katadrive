#!/usr/bin/env bash
# Probe for docs/development/dependency-rules.md §6 (Issue E09-03):
# does examples/cabin-lighting/domain/clippy.toml apply to the domain crate
# only, and does it catch a use through a `use` alias?
# Copies the repository to a temporary directory, adds disallowed uses to the
# domain and the same UnsafeCell use to the app (whose clippy.toml is removed
# in the copy), and runs Clippy on both crates.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
OUT="$ROOT/evidence/test/2026-12-08-e09-03-dependency-rules/logs/clippy-probe.out"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rsync -a --exclude target --exclude .git --exclude __pycache__ "$ROOT/" "$TMP/ws/"
cd "$TMP/ws" || exit 2
rm examples/cabin-lighting/app/clippy.toml
cat >>examples/cabin-lighting/domain/src/lib.rs <<'EOF'
extern crate std;
use core::cell as c;
/// probe
pub fn probe() -> c::UnsafeCell<u8> { std::println!("x"); let _t = std::time::Instant::now(); c::UnsafeCell::new(0) }
EOF
cat >>examples/cabin-lighting/app/src/lib.rs <<'EOF'
/// probe in app (clippy.toml removed in this copy)
pub fn probe() -> core::cell::UnsafeCell<u8> { core::cell::UnsafeCell::new(0) }
EOF
cargo clippy -p kd-lighting-domain -p kd-lighting-app --locked 2>&1 \
  | grep -E "^(warning|error)|-->" | sed -e "s#/private$TMP#<tmp>#g" -e "s#$TMP#<tmp>#g" >"$OUT"
echo "exit_code: ${PIPESTATUS[0]}" >>"$OUT"
cat "$OUT"
