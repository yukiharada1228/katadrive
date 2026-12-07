#!/bin/sh
cd "$1"
for r in success failure skipped cancelled ""; do
  S="$2/summary-$r.md"
  rm -f "$S"
  GITHUB_STEP_SUMMARY="$S" GITHUB_SHA=0000000000000000000000000000000000000000 scripts/ci/summary.sh fmt "$r"
  echo "exit=$?"
  sed -n 5p "$S"
done
