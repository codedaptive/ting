#!/bin/sh
# bin/done-16.sh <answers-dir> [--out FILE]
# Exit: 0 PASS, 1 step failed, 2 usage, 4 FAIL, 6 NOT RUN without FAIL.
set -u
usage() { echo 'usage: bin/done-16.sh <answers-dir> [--out FILE]' >&2; exit 2; }
case $# in
  1) ;;
  3) [ "$2" = --out ] && [ -n "$3" ] || usage ;;
  *) usage ;;
esac
[ -d "$1" ] || usage
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd) || exit 1
PARITY_DONE_ANSWERS=$(CDPATH='' cd -P -- "$1" && pwd -P) || exit 1
dir=$(dirname "$PARITY_DONE_ANSWERS")
out=${3:-"$dir/REPORT-done-16.md"}
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
mkdir -p "$(dirname "$out")" || exit 1
PARITY_DONE_REPORT=$out
PARITY_LINEAGE_REPORTS=$(dirname "$out")
export PARITY_DONE_ANSWERS PARITY_DONE_REPORT PARITY_LINEAGE_REPORTS
sh "$PARITY_DIR/bin/rust-step.sh" done-16 tessera-parity-done-16 "$dir/done-16.log"
rc=$?
case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
echo "done-16: verdicts in $out"
for report in "$PARITY_LINEAGE_REPORTS"/REPORT-lineage-*.md; do
  [ ! -f "$report" ] || echo "done-16: lineage report $report"
done
exit "$rc"
