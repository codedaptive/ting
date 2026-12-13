#!/bin/sh
# Scenario: sync after edits. A throwaway corpus clone is indexed, then edited three ways
# (a symbol added to an existing file, a new file, a file deleted); an explicit sync must show all three, and a
# later edit must be visible to a --fresh query without an explicit sync. The added symbol calls
# CodexMemoryStore.removeState; after the sync, the `== core` steps answer search, callers, callees and impact on the
# edits, and the callees of a test that called the deleted AgentPicker.pick, judged as core answers.
#
#   scenarios/sync-after-edits.sh <fork|tessera> <scenario-dir>     (prints the transcript; bin/run-harness.sh keeps it)
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=$1; dir=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" repo; make_side_dirs || exit 1
repo="$dir/repo"
clone_corpus "$repo" || exit 1
step() { echo "== $1"; }

step "index"
index_or_stop "$repo"

step "edit: add parityAddedSymbol to CodexMemory.swift, add parity_probe.rs, delete AgentPicker.swift"
printf '\nfunc parityAddedSymbol(home: URL) -> String {\n    CodexMemoryStore.removeState(sessionID: "parity", homeDirectory: home)\n    return "parity-added-marker"\n}\n' \
  >>"$repo/apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift"
printf 'pub fn parity_probe_fn() -> u32 {\n    7\n}\n' >"$repo/apps/mootx01/rust/src/parity_probe.rs"
rm "$repo/apps/mootx01/Sources/MootInstallerCore/AgentPicker.swift"

step "checkpoint before sync"
answer tool query "$repo" checkpoint .

step "sync"
answer_exit tool sync "$repo"

step "core search parityAddedSymbol"
answer tool query "$repo" search parityAddedSymbol -l 5 -j
step "core search parity_probe_fn"
answer tool query "$repo" search parity_probe_fn -l 5 -j
step "files under MootInstallerCore matching AgentPicker (deleted)"
answer tool query "$repo" files --filter apps/mootx01/Sources/MootInstallerCore --pattern '**/AgentPicker*' --format flat
step "checkpoint after sync"
answer tool query "$repo" checkpoint .

# The call edge parityAddedSymbol -> CodexMemoryStore.removeState (unique in the corpus), seen from each end. The
# deletion is judged through a test that called AgentPicker.pick: its callees no longer list pick, and still list
# the test's own helpers, so the answer is not empty.
step "core callers removeState"
answer tool query "$repo" callers removeState -l 10 -j
step "core callees parityAddedSymbol"
answer tool call "$repo" callees "{\"symbol\":\"parityAddedSymbol\",\"projectPath\":\"$repo\"}"
step "core impact removeState"
answer tool query "$repo" impact removeState -d 1 -j
step "core callees pickExplicitSingle (AgentPicker.pick deleted)"
answer tool call "$repo" callees "{\"symbol\":\"pickExplicitSingle\",\"projectPath\":\"$repo\"}"

step "edit: add parityLateSymbol, no explicit sync"
printf '\nfunc parityLateSymbol() -> Int {\n    return 42\n}\n' \
  >>"$repo/apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift"
step "search parityLateSymbol --fresh"
answer tool query "$repo" search parityLateSymbol --fresh
step "status"
answer tool query "$repo" status .
