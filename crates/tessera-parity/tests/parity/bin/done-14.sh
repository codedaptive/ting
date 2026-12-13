#!/bin/sh
# The Done 14 check (SPEC-ting-server rules 49 to 51; crates/tessera-parity/tests/parity/README.md): Tessera's
# raw answers of done/uncertainty/forms.tsv, judged once by harness_done_14 for the uncertainty marks, their
# agreement with suspects and what the confidence number is said to mean. Tessera side only: the fork prints none of it.
#
#   crates/tessera-parity/tests/parity/bin/done-14.sh [--out FILE]
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera); harness.conf's PARITY_WORK, CORPUS_COMMIT (its corpus
# cache, PARITY_WORK/corpus, is made by bin/prepare-corpus.sh from CORPUS_SOURCE when missing); PARITY_DONE_DOCS
# (optional): the resolve.md judged. By default it is the judged commit's docs/lanes/resolve.md, copied by
# bin/judged-tree.sh into PARITY_WORK/done-14/judged and kept as evidence; the judged commit is read from
# `$TESSERA_BIN version`, falling back to TESSERA_BUILD_COMMIT, and a missing, unknown or absent commit is a usage
# error (exit 2) before anything else is made.
#
# Steps, in the run root PARITY_WORK/runs/done-14 (refused when it exists, as every run root is; its clone, repo/,
# state and home are removed when the run ends, and every process the run started is stopped then):
#   clone the pinned corpus to repo/ and build its index (the answer is the run root's index.txt);
#   ask each forms.tsv row, in file order, with lib.sh's capture: route query through `tool query <repo> <args...>`,
#   route cli through `tool cli <repo> <args...>`, route call through `tool call <repo> <tool> <json>` with each
#   `<repo>` in the JSON replaced by the clone's path;
#   read every distinct confidence the clone's index records on an edge (sqlite3, its edges' `metadata` JSON; an edge
#   with none recorded is not resolver-scored), while the clone still exists: the values rule 51's table must list.
# Then harness_done_14, once, through bin/rust-step.sh (`ccjin run --live tessera-parity-done-14`, a receipt under
# validation/jin/), with PARITY_DONE_ANSWERS (the answers folder), PARITY_DONE_DOCS (the resolve.md holding the
# confidence table rule 51 asks for) and PARITY_DONE_REPORT (the --out file). It prints one line per rule verdict,
# `rule <n> <answer>: PASS|FAIL: <why>|NOT RUN: <why> ([line <l>; ]<zone> <file>:<line>)`, and ends
# `done-14: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT RUN`, which rust-step.sh prints and maps to this script's
# exit.
#
# Writes, under PARITY_WORK/done-14 (refused, exit 2, when it exists, so a run never mixes with an earlier run's
# answers: move the earlier folder away first): answers/<answer id>.txt (lib.sh's capture form),
# answers/confidences.txt (the index's confidence values, one per line; empty when they could not be read, and the
# judge then reports rule 51's document verdict NOT RUN), judge.log and, unless PARITY_DONE_DOCS is set,
# judged/docs/lanes/resolve.md; the verdicts at --out FILE (its folder is made; default REPORT.txt there), whose path
# ends the last line printed.
#
# Exit codes (rust-step.sh's rule): 0 every rule PASSes; 1 a step failed (the judged docs' copy, the clone, the index,
# a judge step that broke or printed no summary line); 2 a usage error (any argument but --out FILE, no judged
# commit, or CORPUS_SOURCE not set when the corpus cache must be made) or an existing folder; 3 a TESSERA_BIN that is
# not a release build; 4 a verdict FAILs; 6 no verdict FAILs but one is NOT RUN.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: bin/done-14.sh [--out FILE]'
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; out=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin done-14 || exit $?
dir="$PARITY_WORK/done-14"
[ ! -e "$dir" ] || { echo "done-14: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ -n "$out" ] || out="$dir/REPORT.txt"
# Absolute, since the judge step runs from the repo root and a relative --out names the caller's folder.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
answers="$dir/answers"
run="$PARITY_WORK/runs/done-14"

# The confidence table judged by default: the judged commit's, never this harness's own checkout.
if [ -z "${PARITY_DONE_DOCS:-}" ]; then
  commit=$(sh "$PARITY_DIR/bin/judged-tree.sh" "$dir/judged" docs/lanes/resolve.md) || exit $?
  echo "done-14: docs of $commit in $dir/judged"
  PARITY_DONE_DOCS="$dir/judged/docs/lanes/resolve.md"
fi

mkdir -p "$PARITY_WORK"
sh "$PARITY_DIR/bin/prepare-corpus.sh" || exit $?
mkdir -p "$answers" "$(dirname "$out")" || exit 1

# ask_forms <repo>: one answer per forms.tsv row.
ask_forms() {
  repo=$1
  grep -v '^#' "$PARITY_DIR/done/uncertainty/forms.tsv" | while IFS= read -r line; do
    [ -n "$line" ] || continue
    # Split on tabs into the positional parameters: <route> <answer id> <args...>.
    old_ifs=$IFS; IFS='	'; set -f; set -- $line; set +f; IFS=$old_ifs
    route=$1; id=$2; shift 2
    case "$route" in
      query|cli) capture "$answers/$id.txt" tool "$route" "$repo" "$@" ;;
      call) capture "$answers/$id.txt" tool call "$repo" "$1" "$(printf '%s' "$2" | sed "s|<repo>|$repo|g")" ;;
      *) echo "done-14: unknown route '$route' for $id; not asked" >&2; continue ;;
    esac
    echo "  $id (exit $?)"
  done
}

# read_confidences <repo>: answers/confidences.txt, every distinct confidence the clone's index records on an edge,
# ascending. A failed read is reported and leaves the file empty.
read_confidences() {
  db="$1/$(tool index-folder)/$(tool db-name)"
  sqlite3 "$db" "SELECT DISTINCT json_extract(metadata,'\$.confidence') FROM edges \
WHERE json_extract(metadata,'\$.confidence') IS NOT NULL ORDER BY 1;" >"$answers/confidences.txt" ||
    echo "done-14: cannot read the confidence values of $db" >&2
}

# The Tessera side. A subshell, since own_run's exit trap belongs to the shell that owns the run.
(
  SIDE=tessera
  side_env "$run"
  own_run "$run" repo
  make_side_dirs || exit 1
  echo "done-14: run folder $run"
  clone_corpus "$run/repo" || { echo "done-14: cannot clone the corpus to $run/repo" >&2; exit 1; }
  capture "$run/index.txt" tool index "$run/repo" || { echo "done-14: index failed: $run/index.txt" >&2; exit 1; }
  ask_forms "$run/repo"
  read_confidences "$run/repo"
) || exit $?

# The judge step; rust-step.sh prints its summary line and maps its outcome to this script's exit.
PARITY_DONE_ANSWERS=$answers PARITY_DONE_REPORT=$out
export PARITY_DONE_ANSWERS PARITY_DONE_DOCS PARITY_DONE_REPORT
sh "$PARITY_DIR/bin/rust-step.sh" done-14 tessera-parity-done-14 "$dir/judge.log"
rc=$?
case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
echo "done-14: verdicts in $out"
exit "$rc"
