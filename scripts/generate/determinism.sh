#!/usr/bin/env bash
# Determinism, staleness and separation checks of the generator framework
# (Issue E13-01, requirement IDs GEN-01 and EVD-01).
#
#  1. Byte identity: the framework example generator (`inventory`) is run on
#     the same input in two different scratch roots, started from two
#     different working directories, in two run orders. Every output must be
#     byte-identical to the stored golden directory
#     testdata/generate/inventory/expected and must not contain the scratch
#     path, the repository path, $HOME, $USER or an ISO-8601 time stamp.
#  2. Staleness (negative): after the input changes, `check` must exit 1 and
#     leave every file of the root unchanged.
#  3. Separation (negative): `generate` onto a hand-written file must exit 2
#     and leave the file unchanged.
#  4. Evidence: in a scratch Git repository, `generate` and `check` write
#     evidence-v0 records that pass scripts/evidence/check_evidence.py.
#
# Usage: scripts/generate/determinism.sh   (exit 0 = all passed, 1 = a check failed)
# Requires: cargo (rust-toolchain.toml), git, python3 with the packages of
# scripts/evidence/requirements.txt (set PYTHON to choose the interpreter).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
PY="${PYTHON:-python3}"

INPUT=testdata/generate/inventory/input/graph.json
GOLDEN=testdata/generate/inventory/expected
ARGS=(--out-dir "$GOLDEN" --generator inventory --input "$INPUT")

cargo build --locked --quiet -p kd-generate
BIN="$ROOT/target/debug/kd-generate"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
A="$WORK/root-a"
B="$WORK/another-root-b"
C="$WORK/git-root-c"
ELSEWHERE="$WORK/elsewhere"
mkdir -p "$ELSEWHERE"

status=0
fail() {
  echo "FAIL: $*"
  status=1
}
tree_hash() { (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256 | shasum -a 256); }

fresh() {
  rm -rf "$1"
  mkdir -p "$1/$(dirname "$INPUT")"
  cp "$INPUT" "$1/$INPUT"
}

# --- 1. byte identity -------------------------------------------------------
fresh "$A"
fresh "$B"
# Order 1: A (started in the root, relative root) then B (started elsewhere, absolute root).
(cd "$A" && "$BIN" generate --root . "${ARGS[@]}" --no-evidence >/dev/null)
(cd "$ELSEWHERE" && "$BIN" generate --root "$B" "${ARGS[@]}" --no-evidence >/dev/null)
diff -r "$A/$GOLDEN" "$GOLDEN" >/dev/null || fail "root-a output differs from the golden directory"
diff -r "$B/$GOLDEN" "$GOLDEN" >/dev/null || fail "another-root-b output differs from the golden directory"
# Order 2: B then A, from fresh roots.
fresh "$A"
fresh "$B"
(cd "$ELSEWHERE" && "$BIN" generate --root "$B" "${ARGS[@]}" --no-evidence >/dev/null)
(cd "$A" && "$BIN" generate --root "$A" "${ARGS[@]}" --no-evidence >/dev/null)
diff -r "$A/$GOLDEN" "$B/$GOLDEN" >/dev/null || fail "outputs differ between run orders"
diff -r "$A/$GOLDEN" "$GOLDEN" >/dev/null || fail "order-2 output differs from the golden directory"
# Second run on unchanged inputs: nothing is rewritten.
out="$(cd "$A" && "$BIN" generate --root . "${ARGS[@]}" --no-evidence)"
if echo "$out" | grep -qv '^unchanged'; then fail "second run rewrote files: $out"; fi

for needle in "$WORK" "$ROOT" "${HOME:-}" "${USER:-}"; do
  if [ "${#needle}" -ge 3 ] && grep -rqF -- "$needle" "$A/$GOLDEN"; then
    fail "output contains '$needle'"
  fi
done
if grep -rqE '[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}' "$A/$GOLDEN"; then
  fail "output contains a time stamp"
fi
echo "byte identity: $(tree_hash "$A/$GOLDEN" | cut -c1-16) (2 roots, 2 working directories, 2 run orders)"

# --- 2. staleness (negative) ------------------------------------------------
(cd "$A" && "$BIN" check --root . "${ARGS[@]}" >/dev/null) || fail "check on fresh output did not exit 0"
sed -i.bak 's/cargo metadata reader/cargo metadata reader v2/' "$A/$INPUT" && rm "$A/$INPUT.bak"
before="$(tree_hash "$A")"
set +e
(cd "$ELSEWHERE" && "$BIN" check --root "$A" "${ARGS[@]}" >"$WORK/check.out")
rc=$?
set -e
[ "$rc" -eq 1 ] || fail "check after an input change exited $rc (expected 1)"
grep -q '^stale' "$WORK/check.out" || fail "check did not report stale files"
[ "$before" = "$(tree_hash "$A")" ] || fail "check modified files"
echo "staleness: check exit $rc, tree unchanged"

# --- 3. separation (negative) -----------------------------------------------
fresh "$B"
mkdir -p "$B/$GOLDEN/inventory"
printf '# hand written\n' >"$B/$GOLDEN/inventory/summary.md"
before="$(tree_hash "$B")"
set +e
(cd "$B" && "$BIN" generate --root . "${ARGS[@]}" --no-evidence 2>"$WORK/refuse.err" >/dev/null)
rc=$?
set -e
[ "$rc" -eq 2 ] || fail "generate onto a hand-written file exited $rc (expected 2)"
grep -q 'write.refused_overwrite' "$WORK/refuse.err" || fail "no write.refused_overwrite diagnostic"
[ "$before" = "$(tree_hash "$B")" ] || fail "refused run modified files"
echo "separation: generate exit $rc, tree unchanged"

# --- 4. evidence ------------------------------------------------------------
fresh "$C"
git -C "$C" init -q
git -C "$C" add .
git -C "$C" -c user.name=kd-test -c user.email=kd-test@example.invalid -c commit.gpgsign=false \
  commit -q -m fixture
(cd "$C" && "$BIN" generate "${ARGS[@]}" --issue E13-01 --requirement GEN-01 --requirement EVD-01 \
  --evidence-out ev/generate.evidence.json >/dev/null)
(cd "$C" && "$BIN" check "${ARGS[@]}" --issue E13-01 --requirement GEN-01 \
  --evidence-out ev/check.evidence.json >/dev/null)
(cd "$C" && "$BIN" provenance "$GOLDEN/inventory/summary.md" "$GOLDEN/inventory/nodes.csv" >/dev/null) ||
  fail "provenance could not read the headers"
IDENTITY=(--local-identity)
if [ "${CI:-}" = "true" ]; then IDENTITY=(); fi # see docs/architecture/evidence.md R-PRIV-2
"$PY" scripts/evidence/check_evidence.py "${IDENTITY[@]}" \
  "$C/ev/generate.evidence.json" "$C/ev/check.evidence.json" || fail "evidence records failed the checker"
for needle in "$WORK" "$ROOT"; do
  if grep -rqF -- "$needle" "$C/ev"; then fail "evidence contains '$needle'"; fi
done

if [ "$status" -eq 0 ]; then
  echo "result: passed"
else
  echo "result: failed"
fi
exit "$status"
