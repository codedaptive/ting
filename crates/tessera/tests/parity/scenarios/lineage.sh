#!/bin/sh
# lineage.sh <fork|tessera> <scenario-dir>: 0 completed or fork, 1 broken, 2 usage.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
case "${1:-}" in
  fork) echo "scenario not run: lineage layers are Tessera's (ccvcslib trunk and parents); the fork has none"; exit 0 ;;
  tessera) dir=${2:?scenario directory required} ;;
  *) exit 2 ;;
esac
shapes="$PARITY_DIR/scenarios/lineage/shapes.tsv"
selection=${PARITY_LINEAGE:-}
if [ -z "$selection" ]; then
  for corpus in moot ting; do
    for shape in $(awk '!/^#/ && $2 != "given" {print $1}' "$shapes"); do
      selection=${selection:+$selection,}$corpus:$shape
    done
  done
fi
set -f
old_ifs=$IFS; IFS=,; set -- $selection; IFS=$old_ifs
case "$selection" in ,*|*,|*,,*) echo "lineage: empty item in $selection" >&2; exit 2 ;; esac
for item do
  case "$item" in moot:*|ting:*|large:*) ;; *) echo "lineage: unknown corpus in $item" >&2; exit 2 ;; esac
  awk -v shape="${item#*:}" '!/^#/ && $1 == shape {found=1} END {exit !found}' "$shapes" || {
    echo "lineage: unknown shape in $item" >&2; exit 2; }
done
mkdir -p "$(dirname "$dir")" && mkdir "$dir" && mkdir "$dir/answers" || exit 1
failed=0
for item do
  echo "== lineage $item"
  start=$(date +%s)
  sh "$PARITY_DIR/scenarios/lineage/run-shape.sh" "${item%%:*}" "${item#*:}" "$dir/${item%%:*}-${item#*:}" "$dir/answers"
  rc=$?
  echo "exit $rc"
  echo "seconds $(( $(date +%s) - start ))"
  [ "$rc" = 0 ] || failed=1
done
echo "answers $dir/answers"
sh "$PARITY_DIR/bin/done-16.sh" "$dir/answers"
rc=$?
echo "done-16 exit $rc"
case "$rc" in
  0) exit "$failed" ;;
  6) echo "lineage: done-16 judged NOT RUN; see $dir/REPORT-done-16.md" ;;
esac
exit 1
