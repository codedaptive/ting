#!/bin/sh
# Scenario: idle close (docs/SPEC 2). With the idle timeout at 20 s (PARITY_IDLE_MS; 10 minutes in use), a call
# opens the repo's database in the machine server; with no further call the database is closed; the next call
# opens it again. Both products count idle from the call's start, so the timeout must outlast the slowest call
# or the database is closed before the first probe sees it open. Closed means closed in the server and in the builder
# (`open-dbs builder`): the builder holds the repo's writer and watcher, so a server-only probe would miss a database
# the builder still has open. After the database reopens, the `== core` steps answer search, callers, callees and
# impact, judged as core answers: they must survive the close.
#
#   scenarios/idle-close.sh <fork|tessera> <scenario-dir>     (prints the transcript)
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=$1; dir=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" repo; make_side_dirs || exit 1
export PARITY_IDLE_MS=20000
repo="$dir/repo"
clone_corpus "$repo" || exit 1
db="$(cd "$repo" && pwd -P)/$(tool index-folder)/$(tool db-name)"
step() { echo "== $1"; }
db_open() { tool open-dbs | grep -qx "$db"; }
db_closed() { ! db_open && ! tool open-dbs builder | grep -qx "$db"; }

step "index"
index_or_stop "$repo"

step "call: search CodexMemoryStore"
answer_exit -q tool call "$repo" search "{\"query\":\"CodexMemoryStore\",\"limit\":1,\"projectPath\":\"$repo\"}"
echo "database open after the call: $(yes_no wait_until 10 db_open)"

step "no calls"
echo "database closed (server and builder) within 60 s: $(yes_no wait_until 60 db_closed)"

step "call again"
answer_exit tool call "$repo" search "{\"query\":\"CodexMemoryStore\",\"limit\":1,\"projectPath\":\"$repo\"}"
echo "database open again: $(yes_no wait_until 10 db_open)"

# The core answers once the database is open again. The enum CodexMemoryStore has no callers or callees of its own,
# so those two ask about its member removeState (unique in the corpus).
step "core search CodexMemoryStore"
answer tool query "$repo" search CodexMemoryStore -l 1 -j
step "core callers removeState"
answer tool query "$repo" callers removeState -l 10 -j
step "core callees removeState"
answer tool call "$repo" callees "{\"symbol\":\"removeState\",\"projectPath\":\"$repo\"}"
step "core impact CodexMemoryStore"
answer tool query "$repo" impact CodexMemoryStore -d 1 -j
