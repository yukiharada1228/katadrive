#!/usr/bin/env bash
# E23-05 spike: ReqIF round trip of the requirements-v0 registry.
# Usage (from the repository root):
#   STRICTDOC=<venv>/bin/strictdoc PYTHON=<venv>/bin/python \
#     spikes/e23-05-requirements-interop/scripts/run-poc.sh <output dir>
# The python interpreter needs PyYAML and jsonschema (the StrictDoc venv has both
# after `pip install -r spikes/e23-05-requirements-interop/requirements.in`).
# Each step's exit code goes to <out>/out/steps.tsv. The script itself exits 0 when
# every step ran; a non-zero step is recorded, not hidden.
set -u -o pipefail

OUT=${1:?output directory}
PY=${PYTHON:-python3}
SD=${STRICTDOC:-strictdoc}
SPIKE=spikes/e23-05-requirements-interop
TOOL="$PY $SPIKE/scripts/interop.py"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

mkdir -p "$OUT/out" "$OUT/logs"
STEPS="$OUT/out/steps.tsv"
printf 'step\texit_code\n' > "$STEPS"

scrub() { sed -e "s#$WORK#<tmp>#g" -e "s#$PWD#<repo>#g" -e "s#$HOME#<home>#g"; }

# step <name> <command...>: run, log stdout+stderr (paths scrubbed), record exit code.
step() {
  local name=$1; shift
  "$@" > "$WORK/step.log" 2>&1
  local rc=$?
  scrub < "$WORK/step.log" > "$OUT/logs/$name.log"
  printf '%s\t%s\n' "$name" "$rc" >> "$STEPS"
  return 0
}

# copy_converted <conv dir> <dest> <label> <names file>: copy the SDoc made by `strictdoc convert`.
# StrictDoc derives the file name from the document title; a title with no ASCII letters
# (e.g. Japanese) yields ".sdoc" (a dot file), which a plain `*.sdoc` glob misses. List every
# produced file (dot files included) and record its name, since the name itself is a
# round-trip artefact.
copy_converted() {
  local f n=0
  while IFS= read -r f; do
    n=$((n + 1))
    printf '%s\t%s\n' "$3" "$(basename "$f")" >> "$4"
    [ "$n" -eq 1 ] && cp "$f" "$2"
  done < <(find "$1" -maxdepth 1 -type f -name '*.sdoc' | sort)
  [ "$n" -eq 0 ] && printf '%s\t<none>\n' "$3" >> "$4"
  [ "$n" -gt 1 ] && printf '%s\t<warning: %s files, first copied>\n' "$3" "$n" >> "$4"
  return 0
}

# strictdoc: export one SDoc/ReqIF directory to JSON and convert it back to the registry shape.
strictdoc_to_registry() {  # <name> <sdoc dir> <out json>
  step "$1-export-json" "$SD" export "$2" --formats json --output-dir "$WORK/$1-json"
  step "$1-from-json" $TOOL from-strictdoc-json "$WORK/$1-json/json/index.json" "$3"
}

{
  echo "strictdoc: $("$SD" --version 2>&1 | tail -1)"
  echo "python: $("$PY" --version 2>&1)"
  echo "os: $(uname -srm)"
} > "$OUT/out/tools.txt"
"$PY" -m pip freeze 2>/dev/null > "$OUT/out/pip-freeze.txt" || "$PY" -c "import importlib.metadata as m; print('\n'.join(sorted(f'{d.metadata[\"Name\"]}=={d.version}' for d in m.distributions())))" > "$OUT/out/pip-freeze.txt"

step schema-validate "$PY" -c '
import json, sys, yaml
from jsonschema import Draft202012Validator
v = Draft202012Validator(json.load(open("docs/schemas/requirements-v0.schema.json")))
bad = 0
for p in sys.argv[1:]:
    errs = list(v.iter_errors(yaml.safe_load(open(p, encoding="utf-8"))))
    print(p, "errors:", len(errs))
    bad += len(errs)
sys.exit(1 if bad else 0)
' requirements/lighting.yaml "$SPIKE/fixtures/edge.yaml"

for case in lighting edge; do
  if [ "$case" = lighting ]; then REG=requirements/lighting.yaml; else REG=$SPIKE/fixtures/edge.yaml; fi
  D="$OUT/out/$case"
  mkdir -p "$D" "$WORK/$case-sdoc"
  NAMES="$D/convert-filenames.tsv"
  printf 'route\tsdoc_file_name\n' > "$NAMES"
  step "$case-normalize" $TOOL normalize "$REG" "$D/original.json"
  step "$case-to-sdoc" $TOOL to-sdoc "$REG" "$WORK/$case-sdoc/$case.sdoc"
  cp "$WORK/$case-sdoc/$case.sdoc" "$D/registry.sdoc"

  # (0) SDoc only, no ReqIF: does the SDoc mapping itself lose anything?
  strictdoc_to_registry "$case-sdoc" "$WORK/$case-sdoc" "$D/rt-sdoc.json"
  step "$case-compare-sdoc" $TOOL compare "$D/original.json" "$D/rt-sdoc.json" \
    --label "$case: registry -> SDoc -> StrictDoc JSON -> registry" --out-prefix "$D/rt-sdoc"

  for variant in string xhtml; do
    extra=()
    [ "$variant" = xhtml ] && extra=(--reqif-multiline-is-xhtml)
    step "$case-export-reqif-$variant" "$SD" export "$WORK/$case-sdoc" --formats reqif-sdoc \
      ${extra[@]+"${extra[@]}"} --output-dir "$WORK/$case-reqif-$variant"
    cp "$WORK/$case-reqif-$variant/reqif/output.reqif" "$D/strictdoc-$variant.reqif" 2>/dev/null

    # (1) StrictDoc ReqIF -> StrictDoc import -> registry
    step "$case-convert-$variant" "$SD" convert "$D/strictdoc-$variant.reqif" "$WORK/$case-conv-$variant"
    copy_converted "$WORK/$case-conv-$variant" "$D/reimported-$variant.sdoc" "strictdoc-$variant" "$NAMES"
    strictdoc_to_registry "$case-conv-$variant" "$WORK/$case-conv-$variant" "$D/rt-strictdoc-$variant.json"
    step "$case-compare-strictdoc-$variant" $TOOL compare "$D/original.json" "$D/rt-strictdoc-$variant.json" \
      --label "$case: StrictDoc ReqIF ($variant) -> StrictDoc import" --out-prefix "$D/rt-strictdoc-$variant"

    # (2) StrictDoc ReqIF read by a generic XML reader (stand-in for another tool)
    step "$case-generic-read-$variant" $TOOL read-reqif "$D/strictdoc-$variant.reqif" "$D/generic-read-$variant.json"
    step "$case-compare-generic-read-$variant" $TOOL compare "$D/original.json" "$D/generic-read-$variant.json" \
      --label "$case: StrictDoc ReqIF ($variant) -> generic reader" --out-prefix "$D/generic-read-$variant"
  done

  # (3) ReqIF written by a generic writer (stand-in for another tool's export) -> StrictDoc import
  for vt in string integer; do
    step "$case-generic-write-$vt" $TOOL write-reqif "$REG" "$D/generic-$vt.reqif" --version-type "$vt"
    step "$case-generic-convert-$vt" "$SD" convert "$D/generic-$vt.reqif" "$WORK/$case-gconv-$vt"
    copy_converted "$WORK/$case-gconv-$vt" "$D/generic-$vt-reimported.sdoc" "generic-$vt" "$NAMES"
    strictdoc_to_registry "$case-gconv-$vt" "$WORK/$case-gconv-$vt" "$D/rt-generic-$vt.json"
    step "$case-compare-generic-$vt" $TOOL compare "$D/original.json" "$D/rt-generic-$vt.json" \
      --label "$case: generic ReqIF ($vt version) -> StrictDoc import" --out-prefix "$D/rt-generic-$vt"
  done

  # (4) generic writer -> generic reader (control: the mapping itself)
  step "$case-generic-self-read" $TOOL read-reqif "$D/generic-string.reqif" "$D/generic-self.json"
  step "$case-compare-generic-self" $TOOL compare "$D/original.json" "$D/generic-self.json" \
    --label "$case: generic writer -> generic reader (control)" --out-prefix "$D/generic-self"
done

# (5) optional: XSD validation of every ReqIF file (REQIF_XSD = root xsd of a local mirror
#     made by mirror_reqif_xsd.py), plus a negative control that must be INVALID.
if [ -n "${REQIF_XSD:-}" ]; then
  echo "reqif_xsd_root_sha256: $(shasum -a 256 "$REQIF_XSD" | cut -d' ' -f1)" >> "$OUT/out/tools.txt"
  step xsd-validate "$PY" "$SPIKE/scripts/validate_reqif_xsd.py" "$REQIF_XSD" "$OUT"/out/*/*.reqif
  sed 's#<REQ-IF-CONTENT>#<REQ-IF-CONTENT-BROKEN>#; s#</REQ-IF-CONTENT>#</REQ-IF-CONTENT-BROKEN>#' \
    "$OUT/out/lighting/generic-string.reqif" > "$WORK/negative.reqif"
  step xsd-validate-negative "$PY" "$SPIKE/scripts/validate_reqif_xsd.py" "$REQIF_XSD" "$WORK/negative.reqif"
else
  printf 'xsd-validate\tnot_run\n' >> "$STEPS"
fi

cat "$OUT"/out/*/*.report.md > "$OUT/out/summary.md" 2>/dev/null
(cd "$OUT" && find out -type f ! -name SHA256SUMS -print0 | sort -z | xargs -0 shasum -a 256) > "$OUT/SHA256SUMS"
echo "done: $(awk -F'\t' 'NR>1 && $2!=0' "$STEPS" | wc -l | tr -d ' ') non-zero step(s); see $STEPS"
