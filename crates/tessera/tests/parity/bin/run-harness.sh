#!/bin/sh
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=fork; out=""; scenarios=1; queries=1; mcp=0; query_verb=query; scenario_skip='not run (--only-queries)'
lineage=0
usage='usage: bin/run-harness.sh [fork|tessera] [--out DIR] [--only-queries | --only-scenarios] [--mcp] [--lineage SEL]'
while [ $# -gt 0 ]; do
  case "$1" in
    fork|tessera) SIDE=$1 ;;
    --out) out=$2; shift ;;
    --only-queries) scenarios=0 ;;
    --only-scenarios) queries=0 ;;
    --lineage)
      [ "$#" -ge 2 ] || { echo "$usage" >&2; exit 2; }
      lineage=1; queries=0; export PARITY_LINEAGE="$2"; shift ;;
    --mcp) mcp=1 ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
if [ "$mcp" = 1 ] && [ "$SIDE" != fork ]; then echo "$usage" >&2; exit 2; fi
if [ "$queries" = 0 ] && { [ "$scenarios" = 0 ] || [ "$mcp" = 1 ] || [ -z "$out" ]; }; then
  echo "$usage (--only-scenarios needs --out, and takes neither --only-queries nor --mcp)" >&2; exit 2
fi
mode=$SIDE
if [ "$mcp" = 1 ]; then
  mode=fork-mcp; scenarios=0; query_verb=mcp-query; scenario_skip='not run (--mcp: queries only)'
fi
. "$PARITY_DIR/bin/lib.sh"
if [ "$SIDE" = tessera ] && [ -n "${PARITY_BURNDOWN:-}" ]; then require_release_bin run-harness || exit $?; fi
[ -n "$out" ] || { [ "$SIDE" = fork ] && out="$PARITY_DIR/golden/$mode" || out="$PARITY_WORK/answers/$SIDE"; }
mkdir -p "$PARITY_WORK"

if [ "$SIDE" = fork ]; then sh "$PARITY_DIR/bin/prepare-fork.sh" || exit $?; fi
run="$PARITY_WORK/runs/$mode"
side_env "$run"
tool version >/dev/null || { rc=$?; echo "run-harness: $SIDE: not built (adapter exit $rc); nothing written" >&2; exit "$rc"; }
sh "$PARITY_DIR/bin/prepare-corpus.sh" || exit $?

# --only-scenarios makes no repo of its own: each scenario clones and owns its repos.
repo_name=repo
[ "$queries" = 1 ] || repo_name=
own_run "$run" $repo_name
make_side_dirs || exit 1
raw="$run/raw"
echo "run-harness: $SIDE, run folder $run"
skips="$run/skipped.tsv"; : >"$skips"
if [ "$queries" = 0 ]; then
  printf 'index\tbuild\tnot run (--only-scenarios)\n' >>"$skips"
else
  clone_corpus "$run/repo" || exit 1
  index_answer="$raw/index/build.txt"
  if [ "$mcp" = 1 ]; then
    index_answer="$run/index-build.txt"
    printf 'index\tbuild\tCLI index, not an MCP tool (golden/fork/index/build.txt)\n' >>"$skips"
  fi
  capture "$index_answer" tool index "$run/repo" || { echo "run-harness: index failed: $index_answer" >&2; exit 1; }
fi

grep -v '^#' "$PARITY_DIR/queries.tsv" | while IFS= read -r line; do
  [ -n "$line" ] || continue
  # Split on tabs into the positional parameters: <tool> <id> <args...>.
  old_ifs=$IFS; IFS='	'; set -f; set -- $line; set +f; IFS=$old_ifs
  t=$1; id=$2; shift 2
  if [ "$queries" = 0 ]; then
    printf '%s\t%s\tnot run (--only-scenarios)\n' "$t" "$id" >>"$skips"
    continue
  fi
  answer="$raw/$t/$id.txt"
  capture "$answer" tool "$query_verb" "$run/repo" "$t" "$@"
  rc=$?
  if [ "$rc" = 4 ]; then
    # capture ends with the exit marker; the preceding line is the adapter's last stderr line.
    reason=$(tail -2 "$answer" | head -1)
    reason=${reason#fork: skipped: }; reason=${reason#tessera: skipped: }
    printf '%s\t%s\t%s\n' "$t" "$id" "$reason" >>"$skips"
    rm -f "$answer"
  fi
  echo "  $t/$id (exit $rc)"
done

scenario_rc=0
if [ "$scenarios" = 1 ]; then
  for s in "$PARITY_DIR"/scenarios/*.sh; do
    name=$(basename "$s" .sh)
    if [ "$lineage" = 1 ] && [ "$name" != lineage ]; then
      printf 'scenarios\t%s\tnot run (--lineage)\n' "$name" >>"$skips"
      continue
    fi
    echo "  scenario $name"
    capture "$raw/scenarios/$name.txt" sh "$s" "$SIDE" "$run/scen/$name" || scenario_rc=1
  done
else
  for s in "$PARITY_DIR"/scenarios/*.sh; do
    [ -f "$s" ] || continue
    printf 'scenarios\t%s\t%s\n' "$(basename "$s" .sh)" "$scenario_skip" >>"$skips"
  done
fi
# The exit owner proves stop before deleting only this shell's resources, never child-retained repos.

# The run's own paths, for the normaliser: each folder in its spelling, its physical spelling, and the macOS
# firmlink spelling (/System/Volumes/Data/...), which a tool may print for the same folder.
subst="$run/subst.tsv"
: >"$subst"
for pair in "RUN:$run" "WORK:$PARITY_WORK" "FORK:$PARITY_WORK/fork" "HOME:$HOME"; do
  token="<${pair%%:*}>"; dir=${pair#*:}
  phys=$(cd "$dir" 2>/dev/null && pwd -P) || phys=$dir
  printf '%s\t%s\n%s\t%s\n%s\t%s\n' "$token" "$dir" "$token" "$phys" "$token" "/System/Volumes/Data$phys" >>"$subst"
done

echo "run-harness: normalising $raw into $out"
mkdir -p "$out"
# Absolute, since the normalise step runs from the repo root and a relative --out names the caller's folder.
out=$(cd "$out" && pwd)
PARITY_RAW="$raw" PARITY_OUT="$out" PARITY_SUBST="$subst" PARITY_SIDE="$SIDE" \
  sh "$PARITY_DIR/bin/make-step.sh" tessera-parity-normalise >"$run/normalise.log" 2>&1 || {
  echo "run-harness: normalise failed; see $run/normalise.log" >&2; tail -20 "$run/normalise.log" >&2; exit 1; }
if [ -s "$skips" ]; then
  { printf '# tool\tquery\treason\n'; cat "$skips"; } >"$out/skipped.tsv"
else
  rm -f "$out/skipped.tsv"
fi
grep '^parity: normalised' "$run/normalise.log" || {
  echo "run-harness: the normalise step did not run; see $run/normalise.log" >&2; tail -20 "$run/normalise.log" >&2; exit 1; }
echo "run-harness: $(find "$out" -name '*.txt' | wc -l | tr -d ' ') answers, $(du -sk "$out" | cut -f1) KB in $out"
exit "$scenario_rc"
