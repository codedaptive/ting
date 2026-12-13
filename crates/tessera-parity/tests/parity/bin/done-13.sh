#!/bin/sh
# The Done 13 check (SPEC-ting-server rules 45 to 48), Tessera's side only: every callers, impact,
# orphans and affected answer says whether it is complete and why not, an empty answer says what was searched and
# never what exists, and affected says it measures graph reachability, not test coverage.
#
#   crates/tessera-parity/tests/parity/bin/done-13.sh [--out FILE]
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera); harness.conf's PARITY_WORK and CORPUS_COMMIT.
#
# Steps: in the run root PARITY_WORK/runs/done-13 (refused when it exists; own_run stops the server and builder this
# run started and removes its clone when the asking ends, whatever the outcome), clone the corpus at its pin (from
# the PARITY_WORK/corpus cache, which this script does not make: bin/prepare-corpus.sh does; a missing cache fails the
# clone, exit 1), build its index, and ask every row of done/completeness/forms.tsv (its header gives the routes) as
# raw answers.
# Then the judges, once, through bin/rust-step.sh (`ccjin run --live tessera-parity-done-13`, a receipt under
# validation/jin/): the ignored test done::completeness::run_done_13::entry::harness_done_13 reads the answers and
# prints one verdict per rule and answer, `rule <n> <answer>: PASS|FAIL: <why>|NOT RUN: <why> ([line <l>; ]<zone>
# <file>:<line>)`, then `done-13: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT RUN`, which rust-step.sh prints and
# maps to this script's exit.
#
# Writes, under PARITY_WORK/done-13 (refused, exit 2, when it exists, so a run never mixes with an earlier run's
# answers: move the earlier folder away first): answers/<tool>/<id>.txt (lib.sh's capture form), index.txt and
# judge.log; and the verdicts at --out FILE (its folder is made; default DONE-13.txt there), whose path ends the last
# line printed.
#
# Exit codes (rust-step.sh's rule): 0 every verdict PASS; 1 a step failed (the clone, the index, a judge step that
# broke or printed no summary line); 2 a usage error (any argument but --out FILE) or an existing folder; 3 a
# TESSERA_BIN that is not a release build; 4 a verdict FAILs; 6 no verdict FAILs but one is NOT RUN.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: bin/done-13.sh [--out FILE]'
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; out=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin done-13 || exit $?
SIDE=tessera
run="$PARITY_WORK/runs/done-13"
dir="$PARITY_WORK/done-13"
[ ! -e "$run" ] || { echo "done-13: $run exists; move it away for a fresh run" >&2; exit 2; }
[ ! -e "$dir" ] || { echo "done-13: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ -n "$out" ] || out="$dir/DONE-13.txt"
# Absolute, since the judge step runs from the repo root and a relative --out names the caller's folder.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
answers="$dir/answers"
mkdir -p "$answers" "$(dirname "$out")" || exit 1

# ask_forms <repo>: one raw answer per forms.tsv row. A row's arguments go into the positional parameters, split on
# tabs only, as sh has no arrays and a call row's JSON may hold spaces.
ask_forms() {
  _repo=$1
  grep -v '^#' "$PARITY_DIR/done/completeness/forms.tsv" | while IFS='	' read -r route id rest; do
    [ -n "$id" ] || continue
    _ifs=$IFS; IFS='	'; set -f
    # shellcheck disable=SC2086
    set -- $rest
    IFS=$_ifs; set +f
    case "$route" in
      query|cli) capture "$answers/$id.txt" tool "$route" "$_repo" "$@" ;;
      call) capture "$answers/$id.txt" tool call "$_repo" "$1" "${2%%<repo>*}$_repo${2#*<repo>}" ;;
      *) echo "done-13: $id: unknown route '$route'; not asked" >&2 ;;
    esac
  done
}

# The asking, in a subshell: own_run's exit trap stops this run's server and builder when it ends, before judging.
(
  side_env "$run"
  own_run "$run" repo
  make_side_dirs || exit 1
  echo "done-13: run folder $run"
  clone_corpus "$run/repo" || { echo "done-13: cannot clone the corpus to $run/repo" >&2; exit 1; }
  capture "$dir/index.txt" tool index "$run/repo" || { echo "done-13: index failed: $dir/index.txt" >&2; exit 1; }
  ask_forms "$run/repo"
  echo "done-13: $(find "$answers" -name '*.txt' | wc -l | tr -d ' ') answers"
) || exit 1

# The judge step; rust-step.sh prints its summary line and maps its outcome to this script's exit.
PARITY_DONE_ANSWERS=$answers PARITY_DONE_REPORT=$out
export PARITY_DONE_ANSWERS PARITY_DONE_REPORT
sh "$PARITY_DIR/bin/rust-step.sh" done-13 tessera-parity-done-13 "$dir/judge.log"
rc=$?
case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
echo "done-13: verdicts in $out"
exit "$rc"
