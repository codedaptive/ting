#!/bin/sh
# The one command (crates/tessera-parity/tests/parity/README.md): runs the whole harness against one tool and writes its answer set.
#
#   crates/tessera-parity/tests/parity/bin/run-harness.sh [fork|tessera] [--out DIR] [--only-queries | --only-scenarios] [--mcp]
#
# fork (the default) writes CLI goldens to crates/tessera-parity/tests/parity/golden/fork/. fork --mcp writes queries only through
# MCP to golden/fork-mcp/, using PARITY_WORK/runs/fork-mcp. tessera writes PARITY_WORK/answers/tessera
# (never the goldens), using TESSERA_BIN through botlink and its CLI; tessera --mcp is rejected. --out writes elsewhere.
# A counted tessera run (PARITY_BURNDOWN set) refuses, exit 3 before anything is made, a TESSERA_BIN that is not a
# release build (require_release_bin, bin/lib.sh); the fork side is never gated.
# --only-queries and --mcp list omitted scenarios as skipped; unsupported queries go into skipped.tsv, not answers.
# --only-scenarios runs scenarios/*.sh alone: no clone or index of the run's repo, no queries, and the index answer
# and every queries.tsv row listed as skipped. It needs --out, since normalising removes every answer of the out folder
# that the run did not write (the default folders hold the query answers). It is a usage error with --only-queries
# or --mcp, as is a missing --out.
#
# Steps: build the fork if needed; clone the pinned corpus into a fresh run folder, wait for its index and answer
# queries.tsv (--only-scenarios skips these three); run scenarios/*.sh unless omitted; normalise answers through
# `ccjin run --live tessera-parity-normalise`, which records the step as a receipt under validation/jin/.
# --mcp's CLI index answer stays outside raw/. On exit, prove stop before removing
# repo, state and home. Raw answers stay in PARITY_WORK/runs/<side>[-mcp]/raw.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
SIDE=fork; out=""; scenarios=1; queries=1; mcp=0; query_verb=query; scenario_skip='not run (--only-queries)'
usage='usage: bin/run-harness.sh [fork|tessera] [--out DIR] [--only-queries | --only-scenarios] [--mcp]'
while [ $# -gt 0 ]; do
  case "$1" in
    fork|tessera) SIDE=$1 ;;
    --out) out=$2; shift ;;
    --only-queries) scenarios=0 ;;
    --only-scenarios) queries=0 ;;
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
# The step runs as a receipted ccjin check; it must not rebuild the whole workspace into the caller's target directory.
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_RAW="$raw" PARITY_OUT="$out" PARITY_SUBST="$subst" PARITY_SIDE="$SIDE" \
  ccjin run --live tessera-parity-normalise) >"$run/normalise.log" 2>&1 || {
  echo "run-harness: normalise failed; see $run/normalise.log" >&2; tail -20 "$run/normalise.log" >&2; exit 1; }
if [ -s "$skips" ]; then
  { printf '# tool\tquery\treason\n'; cat "$skips"; } >"$out/skipped.tsv"
else
  rm -f "$out/skipped.tsv"
fi
# A command check whose filter matched no test still exits 0, so the summary line is the proof the step ran.
grep '^parity: normalised' "$run/normalise.log" || {
  echo "run-harness: the normalise step did not run; see $run/normalise.log" >&2; tail -20 "$run/normalise.log" >&2; exit 1; }
echo "run-harness: $(find "$out" -name '*.txt' | wc -l | tr -d ' ') answers, $(du -sk "$out" | cut -f1) KB in $out"
exit "$scenario_rc"
