#!/bin/sh
# Done 15 case: a branch switch (SPEC-ting-server rule 55). A corpus clone is indexed at the pinned commit, then
# checked out at df3fc8295 (queries.tsv's commit 9 behind the pin). At once, with no fresh, it asks about a Swift or
# Rust file that differs between the two: explore on the file, and node on a function the pin's copy of that file
# has and the older copy does not; then explore on the file again with fresh. judge_branch_switch reads them.
#
#   done/freshness/cases/branch-switch.sh <scenario-dir> <answers-dir>     (bin/done-15.sh runs it)
#
# Writes <answers-dir>/case/branch-switch/{at-once-explore,at-once-node,fresh-explore}.txt (capture form) and
# facts.tsv: pin and old (full hashes), file, and symbol (the function only the pin's copy defines).
# Exit codes: 0 asked; 1 the clone, its index, the checkout or the search for a differing file failed; the adapter's
# code when Tessera is not built.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/../../.." && pwd)
SIDE=tessera
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/done/freshness/cases/case_lib.sh"
case_start "$1" "$2" branch-switch repo
pin=$(git -C "$repo" rev-parse HEAD)
old=$(git -C "$repo" rev-parse df3fc8295) || exit 1

# pin_only <file>: the first function name a `func` or `fn` line added between old and pin declares in <file>
# that the old copy never mentions; fails when there is none.
pin_only() {
  git -C "$repo" diff -U0 "$old" "$pin" -- "$1" |
    awk '/^\+/ && match($0, /(func|fn) [A-Za-z_][A-Za-z0-9_]*/) { s = substr($0, RSTART, RLENGTH); sub(/^(func|fn) /, "", s); print s }' |
    while IFS= read -r name; do
      git -C "$repo" show "$old:$1" | grep -qw "$name" || { echo "$name"; break; }
    done | grep .
}
file=; symbol=
for f in $(git -C "$repo" diff --name-only --diff-filter=M "$old" "$pin" -- '*.swift' '*.rs'); do
  symbol=$(pin_only "$f") && { file=$f; break; }
done
[ -n "$file" ] || { echo "branch-switch: no file differs between $old and $pin with a function only the pin has" >&2; exit 1; }
fact "$facts" pin "$pin"; fact "$facts" old "$old"; fact "$facts" file "$file"; fact "$facts" symbol "$symbol"
capture "$1/index.txt" tool index "$repo" || { echo "branch-switch: index failed: $1/index.txt" >&2; exit 1; }

git -C "$repo" checkout --quiet --detach "$old" || exit 1
capture "$out/at-once-explore.txt" tool query "$repo" explore "$file" --max-files 1
capture "$out/at-once-node.txt" tool query "$repo" node "$symbol"
capture "$out/fresh-explore.txt" tool query "$repo" explore "$file" --max-files 1 --fresh
exit 0
