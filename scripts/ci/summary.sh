#!/usr/bin/env bash
# Report the result of one CI check job in the run summary (Issue E04-05, OPS-01).
#
# Usage: scripts/ci/summary.sh <check> <job-result>
#   <job-result> is `needs.<job>.result` of GitHub Actions:
#   success | failure | cancelled | skipped (or empty if unknown).
#
# Only `success` is shown as 成功 and exits 0. A skipped or cancelled job is
# shown as 未実行 (not_run) and exits 1, so the summary job never turns a check
# that did not run into a green status.
# Output goes to $GITHUB_STEP_SUMMARY when set, otherwise to stdout.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <check> <job-result>" >&2
  exit 2
fi
check="$1"
job_result="$2"

case "$job_result" in
  success) label="成功"; code="passed"; status=0 ;;
  failure) label="失敗"; code="failed"; status=1 ;;
  skipped) label="未実行（スキップ）"; code="not_run"; status=1 ;;
  cancelled) label="未実行（取消）"; code="not_run"; status=1 ;;
  *) label="未実行（結果不明: '${job_result}'）"; code="not_run"; status=1 ;;
esac

out="${GITHUB_STEP_SUMMARY:-/dev/stdout}"
{
  echo "## CI: ${check}"
  echo
  echo "| 検査 | 結果 | 記録値 | コミット | ログ |"
  echo "|---|---|---|---|---|"
  echo "| ${check} | ${label} | ${code} | ${GITHUB_SHA:-$(git rev-parse HEAD 2>/dev/null || echo unknown)} | artifact \`ci-log-${check}\` |"
  echo
  if [ "$status" -ne 0 ] && [ "$code" = "not_run" ]; then
    echo "この検査は実行されていない．未実行を成功として扱わないため，このジョブは失敗として終了する．"
  fi
} >>"$out"

echo "${check}: ${code} (job result: '${job_result}')"
exit "$status"
