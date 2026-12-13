#!/bin/sh
# The scorecard run (crates/tessera-parity/tests/parity/README.md): both tools on the labelled example set,
# asked only the (answer, id) pairs the labels name, scored once by harness_score, which writes the SCORECARD text.
#
#   crates/tessera-parity/tests/parity/bin/scorecard-harness.sh [--out FILE]
#
# Every scorecard/labels/<example>.tsv is asked, in name order; each needs its scorecard/examples/<example>.
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera); TESSERA_COMMIT (optional): the commit the card names,
# else Tessera's `tool version` line; harness.conf's PARITY_WORK and FORK_COMMIT, and FORK_SOURCE (the fork is built
# by bin/prepare-fork.sh).
#
# Steps, Tessera first, then the fork, each side in its own run root PARITY_WORK/runs/scorecard-<side> (refused when it
# exists, as every run root is; its copies of the examples, repos/, are removed when the side ends):
#   copy each example, scorecard/examples/<example>, to repos/<example>: the whole example as a one-commit git repo,
#   sparse-checked-out (non-cone, git sparse-checkout) to the paths scorecard/examples/<example>.sparse lists when that
#   file exists; build its index; ask each pair, sorted and unique, through the tool's own CLI in JSON. A label row is a
#   non-comment line of five tab fields; its pair is (field 2 without a leading `reasons:`, field 1). The queries keep
#   the published run's flags, so the published number repeats except for a sparse example, whose copy is a sparse
#   checkout the published run did not have:
#     def -> query <id> -l 50 -j; callers -> callers <id> -l 500 -j; callees -> callees <id> -l 500 -j;
#     reach -> impact <id> -d 50 -j
#   (any other answer is an error line on stderr and is not asked).
# Then harness_score, once, through `ccjin run --live tessera-parity-score` (a receipt under validation/jin/): it scores
# both sides' answers and writes the SCORECARD text (render_scorecard_text): the run line (both tools' versions and the
# labels folder), the card, and both sides' misses set against each other.
#
# Writes, under PARITY_WORK/scorecard (refused, exit 2, when it exists, so a run never mixes with an earlier run's
# answers: move the earlier folder away first): answers/<side>/<example>/<answer>/<id>.txt (lib.sh's capture form),
# version-<side>.txt and score.log; and the SCORECARD text at --out FILE (its folder is made; default SCORECARD.md
# there), whose path ends the last line printed.
#
# Exit codes: 0 written; 1 a step failed (an index, a score step that failed or printed no summary line); 2 a usage
# error (any argument but --out FILE, or FORK_SOURCE not set when the fork is not built), a label file with no
# example, or an existing folder; 3 a TESSERA_BIN that is not a release build; a side's adapter exit code when its
# tool is not built.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
usage='usage: bin/scorecard-harness.sh [--out FILE]'
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; out=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin scorecard-harness || exit $?
labels="$PARITY_DIR/scorecard/labels"
examples=""
for f in "$labels"/*.tsv; do [ -f "$f" ] && examples="$examples $(basename "$f" .tsv)"; done
for ex in $examples; do
  [ -d "$PARITY_DIR/scorecard/examples/$ex" ] || { echo "scorecard-harness: no example for '$ex'" >&2; exit 2; }
done
dir="$PARITY_WORK/scorecard"
[ ! -e "$dir" ] || { echo "scorecard-harness: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ -n "$out" ] || out="$dir/SCORECARD.md"
# Absolute, since the score step runs from the repo root and a relative --out names the caller's folder.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
answers="$dir/answers"

mkdir -p "$PARITY_WORK"
sh "$PARITY_DIR/bin/prepare-fork.sh" || exit $?
mkdir -p "$answers" "$(dirname "$out")" || exit 1

# copy_example <example> <dest>: the example's copy to index (the header gives the rule).
copy_example() {
  _src="$PARITY_DIR/scorecard/examples/$1"
  mkdir -p "$2" && cp -Rp "$_src/." "$2/" && git -C "$2" init --quiet && git -C "$2" add -A &&
    git -C "$2" -c user.name=parity -c user.email=parity@localhost -c commit.gpgsign=false commit --quiet -m example ||
    return 1
  [ -f "$_src.sparse" ] || return 0
  # Every listed path must exist: git's non-cone set accepts a pattern that matches nothing and leaves an empty
  # checkout with exit 0, so a typo would otherwise index nothing.
  # The `-n` test reads a last line with no newline, which grep below passes to git too.
  while IFS= read -r _path || [ -n "$_path" ]; do
    [ -z "$_path" ] || [ -e "$_src/$_path" ] ||
      { echo "scorecard-harness: $1.sparse lists '$_path', which the example does not hold" >&2; return 1; }
  done <"$_src.sparse"
  # Non-cone, since cone mode also keeps the root's own files; the set writes both what Tessera reads to name
  # not-indexed (the index's skip-worktree bits) and what the fork's sparseCheckoutStamp reads
  # (.git/info/sparse-checkout); each listed path is one pattern anchored at the root, matching a file or a folder.
  grep -v '^$' "$_src.sparse" | sed 's|.*|/&|' | git -C "$2" sparse-checkout set --no-cone --stdin
}

# ask_pairs <example> <repo>: one answer per labelled pair, from this side's tool.
ask_pairs() {
  _ex=$1; _repo=$2
  grep -v '^#' "$labels/$_ex.tsv" | awk -F '\t' 'NF == 5 { a = $2; sub(/^reasons:/, "", a); print a "\t" $1 }' |
    LC_ALL=C sort -u | while IFS='	' read -r answer id; do
    # The query's arguments go into the positional parameters, as sh has no arrays.
    case "$answer" in
      def) set -- query "$id" -l 50 -j ;;
      callers) set -- callers "$id" -l 500 -j ;;
      callees) set -- callees "$id" -l 500 -j ;;
      reach) set -- impact "$id" -d 50 -j ;;
      *) echo "scorecard-harness: $SIDE: $_ex: unknown answer '$answer' for $id; not asked" >&2; continue ;;
    esac
    capture "$answers/$SIDE/$_ex/$answer/$id.txt" tool cli "$_repo" "$@"
  done
}

# run_side <side>: one side's answers. A subshell, since own_run's exit trap belongs to the shell that owns the run.
run_side() (
  SIDE=$1
  run="$PARITY_WORK/runs/scorecard-$SIDE"
  side_env "$run"
  tool version >"$dir/version-$SIDE.txt" ||
    { rc=$?; echo "scorecard-harness: $SIDE: not built (adapter exit $rc); no answers written" >&2; exit "$rc"; }
  own_run "$run" repos
  make_side_dirs || exit 1
  echo "scorecard-harness: $SIDE, run folder $run"
  for ex in $examples; do
    repo="$run/repos/$ex"
    copy_example "$ex" "$repo" || { echo "scorecard-harness: $SIDE: cannot copy $ex to $repo" >&2; exit 1; }
    capture "$run/index-$ex.txt" tool index "$repo" ||
      { echo "scorecard-harness: $SIDE: index of $ex failed: $run/index-$ex.txt" >&2; exit 1; }
    ask_pairs "$ex" "$repo"
    echo "  $ex: $(find "$answers/$SIDE/$ex" -name '*.txt' 2>/dev/null | wc -l | tr -d ' ') answers"
  done
)

run_side tessera || exit $?
run_side fork || exit $?
commit=${TESSERA_COMMIT:-$(head -1 "$dir/version-tessera.txt")}
run_line="Run: Tessera \`$(head -1 "$dir/version-tessera.txt")\`, fork \`$(head -1 "$dir/version-fork.txt")\`, labels crates/tessera-parity/tests/parity/scorecard/labels/."

# The score step. A command check whose filter matched no test still exits 0, so the summary line is the proof it ran.
log="$dir/score.log"
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_SCORE_ANSWERS="$answers" PARITY_SCORE_COMMIT="$commit" \
  PARITY_SCORE_RUN="$run_line" PARITY_SCORECARD="$out" ccjin run --live tessera-parity-score) >"$log" 2>&1 || {
  echo "scorecard-harness: the score step failed; see $log" >&2; tail -20 "$log" >&2; exit 1; }
grep '^scorecard: scored' "$log" || {
  echo "scorecard-harness: the score step did not run; see $log" >&2; tail -20 "$log" >&2; exit 1; }
echo "scorecard-harness: SCORECARD text in $out"
