#!/bin/sh
# The Done 15 check (SPEC-ting-server rules 52 to 56; crates/tessera-parity/tests/parity/README.md): every answer
# names the index state it came from, and four scripted cases show source and relationships from one state, Tessera
# side only (the fork prints none of this). Judged once by harness_done_15 on the raw answers.
#
#   crates/tessera-parity/tests/parity/bin/done-15.sh [--out FILE]
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera); harness.conf's PARITY_WORK (its corpus/ cache is made by
# bin/prepare-corpus.sh from CORPUS_SOURCE when missing).
#
# Steps, each on its own throwaway corpus clone with its own state dir, under the run root PARITY_WORK/runs/done-15
# (refused when it exists, as every run root is, and owned by this script, own_run; each step owns its folder inside
# it, queries/ or case-<case>/, as a scenario does, and removes its clone, state and home when it ends):
#   done/freshness/queries.sh: the clone indexed once and left alone, then every row of queries.tsv asked as
#     bin/run-harness.sh asks it, the JSON form of each CLI command queries.tsv asks only in text, the CLI's grep with
#     hits and with none, and callers of a missing symbol (guidance), text and JSON;
#   done/freshness/cases/edit-while-query.sh, branch-switch.sh, copied-in.sh, cut-short.sh: the four cases (each
#     script's header says what it does).
# Then harness_done_15, once, through bin/rust-step.sh (`ccjin run --live tessera-parity-done-15`, a receipt under
# validation/jin/): one line per rule verdict,
# `rule <n> <answer>: PASS|FAIL: <why>|NOT RUN: <why> ([line <l>; ]<zone> <file>:<line>)`, then
# `done-15: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT RUN`, which rust-step.sh prints and maps to this script's
# exit.
#
# Writes, under PARITY_WORK/done-15 (refused, exit 2, when it exists, so a run never mixes with an earlier run's
# answers: move the earlier folder away first): answers/<tool>/<id>.txt, answers/facts.tsv and answers/skipped.tsv
# (queries.sh), answers/case/<case>/<step>.txt and facts.tsv (the cases), each answer raw in lib.sh's capture form;
# done-15.log (the Rust step's output); and the verdicts at --out FILE (its folder is made; default REPORT.md there),
# whose path ends the last line printed.
#
# Exit codes (rust-step.sh's rule): 0 every verdict PASS; 1 a step failed (preparing the corpus, a clone or index, a
# Rust step that broke or printed no summary line), or a case script failed (after the summary and the verdicts' path
# are printed, whatever was judged); 2 a usage error (any argument but --out FILE, or CORPUS_SOURCE not set when the
# corpus cache must be made) or an existing folder; 3 a TESSERA_BIN that is not a release build; 4 a verdict FAILs; 6 no
# verdict FAILs but one is NOT RUN.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: bin/done-15.sh [--out FILE]'
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; out=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin done-15 || exit $?
dir="$PARITY_WORK/done-15"
run="$PARITY_WORK/runs/done-15"
[ ! -e "$dir" ] || { echo "done-15: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ ! -e "$run" ] || { echo "done-15: $run exists; choose a new run location" >&2; exit 2; }
[ -n "$out" ] || out="$dir/REPORT.md"
# Absolute, since the Rust step runs from the repo root and a relative --out names the caller's folder.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
answers="$dir/answers"
mkdir -p "$PARITY_WORK" || exit 1
# prepare-corpus's exit 2 is its usage error (CORPUS_SOURCE unset); any other failure, git's own code included under
# its set -e, is a failed step here, never read as 3 (not a release build) or a verdict code.
sh "$PARITY_DIR/bin/prepare-corpus.sh"
case $? in 0) ;; 2) exit 2 ;; *) exit 1 ;; esac
# The run root is this shell's (own_run): its exit trap stops anything of the root's state dir and removes state and
# home; each step below owns its own folder inside it.
SIDE=tessera
side_env "$run"; require_tool; own_run "$run"; make_side_dirs || exit 1
mkdir -p "$answers" "$(dirname "$out")" || exit 1

step_rc=0
echo "done-15: queries, run folder $run/queries"
sh "$PARITY_DIR/done/freshness/queries.sh" "$run/queries" "$answers" || step_rc=1
for c in edit-while-query branch-switch copied-in cut-short; do
  echo "done-15: case $c, run folder $run/case-$c"
  sh "$PARITY_DIR/done/freshness/cases/$c.sh" "$run/case-$c" "$answers" || step_rc=1
done

# The Rust step; rust-step.sh prints its summary line and maps its outcome to this script's exit.
PARITY_DONE_ANSWERS=$answers PARITY_DONE_REPORT=$out
export PARITY_DONE_ANSWERS PARITY_DONE_REPORT
sh "$PARITY_DIR/bin/rust-step.sh" done-15 tessera-parity-done-15 "$dir/done-15.log"
rc=$?
case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
echo "done-15: verdicts in $out"
[ "$step_rc" -eq 0 ] || exit 1
exit "$rc"
