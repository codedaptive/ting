#!/bin/sh
# Done 15 case: an index copied in from a sibling worktree (SPEC-ting-server rules 11, 12 and 55). A corpus clone
# is indexed at the pinned commit A and asked once (its state is the sibling state); a worktree wt of it is added at
# df3fc8295, commit B (queries.tsv's commit 9 behind the pin), and asked the same query twice: the first call there
# (which copies the sibling's index in), then with fresh. judge_copied_in reads them.
#
#   done/freshness/cases/copied-in.sh <scenario-dir> <answers-dir>     (bin/done-15.sh runs it)
#
# Writes <answers-dir>/case/copied-in/{main,first,fresh}.txt (capture form) and facts.tsv: a and b (full hashes), and
# wt-indexed-before (yes when wt had an index before its first call; it must not).
# Exit codes: 0 asked; 1 the clone, its index or the worktree failed; the adapter's code when Tessera is not built.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/../../.." && pwd)
SIDE=tessera
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/done/freshness/cases/case_lib.sh"
case_start "$1" "$2" copied-in repo wt
a=$(git -C "$repo" rev-parse HEAD)
b=$(git -C "$repo" rev-parse df3fc8295) || exit 1
fact "$facts" a "$a"; fact "$facts" b "$b"
capture "$1/index.txt" tool index "$repo" || { echo "copied-in: index failed: $1/index.txt" >&2; exit 1; }
capture "$out/main.txt" tool query "$repo" callers insertEntry -l 10

wt="$1/wt"
mkdir "$wt" && git -C "$repo" worktree add --quiet --detach "$wt" "$b" || exit 1
wt=$(cd "$wt" && pwd -P)
fact "$facts" wt-indexed-before "$(yes_no test -e "$wt/$(tool index-folder)/$(tool db-name)")"
capture "$out/first.txt" tool query "$wt" callers insertEntry -l 10
capture "$out/fresh.txt" tool query "$wt" callers insertEntry -l 10 --fresh
exit 0
