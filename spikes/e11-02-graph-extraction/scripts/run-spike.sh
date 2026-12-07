#!/usr/bin/env bash
# E11-02 extraction spike runner (throwaway).
#
# usage: spikes/e11-02-graph-extraction/scripts/run-spike.sh <out-dir>
#
# Runs five extraction methods on the stand-in fixture, in two copies of the
# fixture placed at different absolute paths, twice per copy, and records the
# SHA-256 of every raw and normalised output so determinism can be judged.
# Absolute paths in the saved logs are replaced by <tmp>, <repo>, <home>.
set -u -o pipefail

SPIKE="$(cd "$(dirname "$0")/.." && pwd -P)"
REPO="$(cd "$SPIKE/../.." && pwd -P)"
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
mkdir -p "$OUT/out" "$OUT/logs"
WORK="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$WORK"' EXIT

# Copies live outside the repository, so pin the toolchain explicitly from
# the repository's rust-toolchain.toml (ADR-0006).
CHANNEL="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$REPO/rust-toolchain.toml")"
export RUSTUP_TOOLCHAIN="$CHANNEL"
export CARGO_TERM_COLOR=never
PY="python3 -I $SPIKE/scripts/spike_tools.py"
TIMES="$OUT/out/timings.tsv"
HASHES="$WORK/hashes.tsv"
: > "$HASHES"
printf 'method\tcopy\trun\tseconds\n' > "$TIMES"

sha() { shasum -a 256 "$1" | cut -d' ' -f1; }
record() { printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$(sha "$4")" >> "$HASHES"; }
now() { python3 -I -c 'import time; print(time.perf_counter())'; }
elapsed() { python3 -I -c "print(f'{$2 - $1:.2f}')"; }

{
  echo "RUSTUP_TOOLCHAIN=$RUSTUP_TOOLCHAIN"
  rustc --version
  cargo --version
  rust-analyzer --version
  python3 --version
  uname -sm
} > "$OUT/out/tool-versions.txt" 2>&1

echo "== build probes" | tee "$OUT/logs/build-probes.log"
CARGO_TARGET_DIR="$WORK/probe-target" cargo build --release --locked --quiet \
  --manifest-path "$SPIKE/probes/Cargo.toml" >> "$OUT/logs/build-probes.log" 2>&1 \
  || { echo "probe build failed"; exit 2; }
SYN="$WORK/probe-target/release/syn-probe"
SCIPP="$WORK/probe-target/release/scip-probe"

mkdir -p "$WORK/a" "$WORK/b"
cp -R "$SPIKE/fixture" "$WORK/a/fixture"
cp -R "$SPIKE/fixture" "$WORK/b/another-name"
rm -rf "$WORK/a/fixture/target" "$WORK/b/another-name/target"
echo '{"cargo":{"features":["welcome"]}}' > "$WORK/ra-welcome.json"

for copy in a b; do
  if [ "$copy" = a ]; then FX="$WORK/a/fixture"; else FX="$WORK/b/another-name"; fi
  for run in 1 2; do
    R="$WORK/res-$copy-$run"; mkdir -p "$R"
    L="$OUT/logs/$copy-$run"; mkdir -p "$L"

    # 1. syn (syntax only)
    t0=$(now); "$SYN" "$FX" > "$R/syn.json" 2> "$L/syn.err"; echo "exit=$?" >> "$L/syn.err"
    printf 'syn\t%s\t%s\t%s\n' "$copy" "$run" "$(elapsed "$t0" "$(now)")" >> "$TIMES"
    record syn.json "$copy" "$run" "$R/syn.json"

    # 2. hand-written metadata cross-checked with syn
    $PY manual "$FX/katadrive-meta.toml" "$R/syn.json" > "$R/manual.json" 2> "$L/manual.err"
    echo "exit=$?" >> "$L/manual.err"
    record manual.json "$copy" "$run" "$R/manual.json"
    $PY manual "$FX/katadrive-meta.negative.toml" "$R/syn.json" > "$R/manual-negative.json" 2> "$L/manual-negative.err"
    echo "exit=$?" >> "$L/manual-negative.err"
    record manual-negative.json "$copy" "$run" "$R/manual-negative.json"

    # 3. cargo metadata
    t0=$(now)
    (cd "$FX" && cargo metadata --format-version 1 --no-deps --offline) > "$R/cargo-metadata.raw.json" 2> "$L/cargo-metadata.err"
    echo "exit=$?" >> "$L/cargo-metadata.err"
    printf 'cargo-metadata\t%s\t%s\t%s\n' "$copy" "$run" "$(elapsed "$t0" "$(now)")" >> "$TIMES"
    record cargo-metadata.raw.json "$copy" "$run" "$R/cargo-metadata.raw.json"
    $PY cargo-meta "$R/cargo-metadata.raw.json" > "$R/cargo-metadata.json"
    record cargo-metadata.json "$copy" "$run" "$R/cargo-metadata.json"

    # 4. rustdoc JSON (needs -Z unstable-options; stable needs RUSTC_BOOTSTRAP=1)
    for cfg in default welcome; do
      feat=(); [ "$cfg" = welcome ] && feat=(--features welcome)
      rm -rf "$FX/target"
      t0=$(now)
      (cd "$FX" && RUSTC_BOOTSTRAP=1 cargo rustdoc --lib --offline ${feat[@]+"${feat[@]}"} -- \
        -Z unstable-options --output-format json --document-private-items) > "$L/rustdoc-$cfg.log" 2>&1
      echo "exit=$?" >> "$L/rustdoc-$cfg.log"
      printf 'rustdoc-json(%s,cold)\t%s\t%s\t%s\n' "$cfg" "$copy" "$run" "$(elapsed "$t0" "$(now)")" >> "$TIMES"
      cp "$FX/target/doc/lighting_standin.json" "$R/rustdoc-$cfg.raw.json"
      record "rustdoc-$cfg.raw.json" "$copy" "$run" "$R/rustdoc-$cfg.raw.json"
      $PY rustdoc "$R/rustdoc-$cfg.raw.json" "$FX" > "$R/rustdoc-$cfg.json"
      record "rustdoc-$cfg.json" "$copy" "$run" "$R/rustdoc-$cfg.json"
    done
    rm -rf "$FX/target"

    # 5. rust-analyzer SCIP (one cargo configuration per run)
    for cfg in default welcome; do
      opt=(); [ "$cfg" = welcome ] && opt=(--config-path "$WORK/ra-welcome.json")
      t0=$(now)
      rust-analyzer scip "$FX" --output "$R/index-$cfg.scip" ${opt[@]+"${opt[@]}"} > "$L/scip-$cfg.log" 2>&1
      echo "exit=$?" >> "$L/scip-$cfg.log"
      printf 'rust-analyzer-scip(%s)\t%s\t%s\t%s\n' "$cfg" "$copy" "$run" "$(elapsed "$t0" "$(now)")" >> "$TIMES"
      record "index-$cfg.scip(raw)" "$copy" "$run" "$R/index-$cfg.scip"
      "$SCIPP" "$R/index-$cfg.scip" > "$R/scip-$cfg.dump.json"
      record "scip-$cfg.dump.json" "$copy" "$run" "$R/scip-$cfg.dump.json"
      $PY scip "$R/scip-$cfg.dump.json" > "$R/scip-$cfg.json"
      record "scip-$cfg.json" "$copy" "$run" "$R/scip-$cfg.json"
    done
    rm -rf "$FX/target"
  done
done

# rustdoc JSON on the pinned stable toolchain without RUSTC_BOOTSTRAP (expected to fail).
(cd "$WORK/a/fixture" && cargo rustdoc --lib --offline -- --output-format json) \
  > "$OUT/logs/rustdoc-stable-no-bootstrap.log" 2>&1
echo "exit=$?" >> "$OUT/logs/rustdoc-stable-no-bootstrap.log"
rm -rf "$WORK/a/fixture/target"

# Determinism table: identical across 2 runs x 2 locations?
python3 -I - "$HASHES" > "$OUT/out/determinism.tsv" <<'EOF'
import sys
from collections import defaultdict
rows = defaultdict(dict)
for line in open(sys.argv[1]):
    art, copy, run, h = line.rstrip("\n").split("\t")
    rows[art][f"{copy}{run}"] = h
print("artifact\tsame_dir_runs_equal\tall_four_equal\ta1\ta2\tb1\tb2")
for art in sorted(rows):
    r = rows[art]
    same = r["a1"] == r["a2"] and r["b1"] == r["b2"]
    allq = len({r[k] for k in ("a1", "a2", "b1", "b2")}) == 1
    print(f"{art}\t{same}\t{allq}\t" + "\t".join(r[k][:16] for k in ("a1", "a2", "b1", "b2")))
EOF

# Keep the normalised outputs of copy a, run 1 (raw outputs contain absolute paths).
for f in syn.json manual.json manual-negative.json cargo-metadata.json \
         rustdoc-default.json rustdoc-welcome.json scip-default.json scip-welcome.json; do
  cp "$WORK/res-a-1/$f" "$OUT/out/$f"
done

# Scrub absolute paths from logs and outputs.
for f in $(find "$OUT" -type f \( -name '*.log' -o -name '*.err' -o -name '*.json' -o -name '*.txt' -o -name '*.tsv' \)); do
  sed -i.bak -e "s#$WORK#<tmp>#g" -e "s#${WORK#/private}#<tmp>#g" -e "s#$REPO#<repo>#g" -e "s#$HOME#<home>#g" "$f" && rm -f "$f.bak"
done
echo "done: $OUT"
