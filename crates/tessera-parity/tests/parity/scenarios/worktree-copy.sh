#!/bin/sh
# Scenario: worktree copies (docs/SPEC 11-12). A corpus clone is indexed; a new worktree of it, with one file
# edited, gets its first MCP call. The worktree must get its own index copied from the sibling (no cold build),
# answer an unchanged symbol from it, and after a fresh call answer the edited file's new symbol too. The new symbol
# calls CodexMemoryStore.removeState; the `== core` steps in wt (search, callers, callees, impact) are judged as core
# answers, and the main checkout's search for the new symbol stays a plain step (it must find nothing).
#
#   scenarios/worktree-copy.sh <fork|tessera> <scenario-dir>     (prints the transcript)
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=$1; dir=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" repo wt; make_side_dirs || exit 1
repo="$dir/repo"; wt="$dir/wt"
clone_corpus "$repo" || exit 1
db_path="$(tool index-folder)/$(tool db-name)"
step() { echo "== $1"; }
# tool_job_ok <kind> <root>: a job of that kind on that root has ended ok.
tool_job_ok() { tool jobs | grep -qx "end $1 $2 ok"; }

step "index the main checkout"
index_or_stop "$repo"

step "add worktree wt (branch parity-wt) and edit CodexMemory.swift in it"
mkdir "$wt" || exit 1
git -C "$repo" worktree add --quiet -b parity-wt "$wt" HEAD; rc=$?; echo "exit $rc"
[ "$rc" = 0 ] || exit "$rc"
wt=$(cd "$wt" && pwd -P)
printf '\nfunc parityWorktreeSymbol(home: URL) -> String {\n    CodexMemoryStore.removeState(sessionID: "parity", homeDirectory: home)\n    return "parity-worktree-marker"\n}\n' \
  >>"$wt/apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift"
echo "wt has an index before the first call: $(yes_no test -f "$wt/$db_path")"

step "core search CodexMemoryStore in wt (the first call there; unchanged in wt)"
answer tool call "$wt" search "{\"query\":\"CodexMemoryStore\",\"limit\":3,\"projectPath\":\"$wt\"}"
# Its own header, so the verdicts below are not read as part of the core answer.
step "wt's index after the first call"
echo "wt has an index after the first call: $(yes_no test -f "$wt/$db_path")"
echo "a copy (seed) of the sibling's index into wt ended ok: $(yes_no tool_job_ok seed "$wt")"
echo "a cold build of wt ran: $(yes_no job_line start cold-build "$wt")"

step "fresh status call in wt (waits for the catch-up)"
answer_exit -q tool call "$wt" status "{\"projectPath\":\"$wt\",\"fresh\":true}"
verdict "a catch-up of wt ended ok" wait_until 60 tool_job_ok catch-up "$wt"

step "core search parityWorktreeSymbol in wt"
answer tool call "$wt" search "{\"query\":\"parityWorktreeSymbol\",\"limit\":3,\"projectPath\":\"$wt\"}"
# The call edge parityWorktreeSymbol -> CodexMemoryStore.removeState (unique in the corpus), seen from each end.
step "core callers removeState in wt"
answer tool query "$wt" callers removeState -l 10 -j
step "core callees parityWorktreeSymbol in wt"
answer tool call "$wt" callees "{\"symbol\":\"parityWorktreeSymbol\",\"projectPath\":\"$wt\"}"
step "core impact removeState in wt"
answer tool query "$wt" impact removeState -d 1 -j
step "search parityWorktreeSymbol in the main checkout (must not see the worktree's edit)"
answer_exit tool call "$repo" search "{\"query\":\"parityWorktreeSymbol\",\"limit\":3,\"projectPath\":\"$repo\"}"
