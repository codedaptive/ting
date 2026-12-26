#!/bin/sh
# Done 15 case: an edit made while a query runs (SPEC-ting-server rules 54 and 55). A corpus clone is indexed;
# two queries that show source with its relationships start in the background (explore on the new function and its
# callee, node on the new function with its code), and while they run a function is appended to CodexMemory.swift:
# parityEditProbe, which calls the existing CodexMemoryStore.removeState and returns the marker "parity-edit-marker".
# Once both have answered, the same two are asked again (no fresh). judge_edit_while_query (rule 55) and
# judge_edit_one_state (rule 54) read them.
#
#   done/freshness/cases/edit-while-query.sh <scenario-dir> <answers-dir>     (bin/done-15.sh runs it)
#
# Writes <answers-dir>/case/edit-while-query/{during,after}-{explore,node}.txt (capture form) and facts.tsv: file, fn,
# callee, marker, and edited-first (yes when the edit was on disk before either answer was written).
# Exit codes: 0 asked; 1 the clone or its index failed; the adapter's code when Tessera is not built.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/../../.." && pwd)
SIDE=tessera
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/done/freshness/cases/case_lib.sh"
case_start "$1" "$2" edit-while-query repo
file=apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift
fact "$facts" file "$file"; fact "$facts" fn parityEditProbe; fact "$facts" callee removeState; fact "$facts" marker parity-edit-marker
capture "$1/index.txt" tool index "$repo" || { echo "edit-while-query: index failed: $1/index.txt" >&2; exit 1; }

capture "$out/during-explore.txt" tool query "$repo" explore "parityEditProbe removeState" --max-files 1 &
capture "$out/during-node.txt" tool query "$repo" node parityEditProbe &
printf '\nfunc parityEditProbe(home: URL) -> String {\n    CodexMemoryStore.removeState(sessionID: "parity", homeDirectory: home)\n    return "parity-edit-marker"\n}\n' \
  >>"$repo/$file"
if [ -e "$out/during-explore.txt" ] || [ -e "$out/during-node.txt" ]; then fact "$facts" edited-first no; else fact "$facts" edited-first yes; fi
# Both answers are background jobs of this shell, so wait returns once each has written its file.
wait

capture "$out/after-explore.txt" tool query "$repo" explore "parityEditProbe removeState" --max-files 1
capture "$out/after-node.txt" tool query "$repo" node parityEditProbe
exit 0
