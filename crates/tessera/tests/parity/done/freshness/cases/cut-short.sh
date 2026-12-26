#!/bin/sh
# Done 15 case: a build cut short (SPEC-ting-server rule 56). A cold build (tool index) of a corpus clone starts
# in the background; once it is writing (its index database holds more than 1 MiB) every Tessera process of this run
# is killed with SIGKILL, each one first proved this run's (run_pids: TESSERA_BIN with this run's state dir in its
# environment). Then callers is asked, MCP text and CLI JSON. judge_cut_short reads them.
#
#   done/freshness/cases/cut-short.sh <scenario-dir> <answers-dir>     (bin/done-15.sh runs it)
#
# Writes <answers-dir>/case/cut-short/{index,callers-text,callers-json}.txt (capture form) and facts.tsv: head (the
# clone's HEAD), killed (yes when at least one proved pid was killed and gone), why (when not), pids (those killed).
# Exit codes: 0 asked, whether or not the kill could be made (the judge gives NOT RUN for a case it could not
# script); 1 the clone failed; the adapter's code when Tessera is not built.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/../../.." && pwd)
SIDE=tessera
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/done/freshness/cases/case_lib.sh"
case_start "$1" "$2" cut-short repo
fact "$facts" head "$(git -C "$repo" rev-parse HEAD)"
db="$repo/$(tool index-folder)/$(tool db-name)"
# writing: the database exists and is past 1 MiB, so the build has begun writing rows.
writing() { [ -f "$db" ] && [ "$(wc -c <"$db")" -gt 1048576 ]; }
none_alive() { for _p in $pids; do kill -0 "$_p" 2>/dev/null && return 1; done; return 0; }

capture "$out/index.txt" tool index "$repo" &
build=$!
pids=
if ! wait_until "${PARITY_READY_TIMEOUT_S:-1200}" writing; then
  fact "$facts" killed no; fact "$facts" why "the index database never passed 1 MiB"
elif pids=$(run_pids) && [ -n "$pids" ]; then
  # shellcheck disable=SC2086 # one pid per word
  kill -KILL $pids
  if wait_until 20 none_alive; then fact "$facts" killed yes; else fact "$facts" killed no; fact "$facts" why "a killed pid did not exit"; fi
  fact "$facts" pids "$(echo $pids)"
else
  fact "$facts" killed no; fact "$facts" why "no process of this run was found writing; the build may have finished first"
fi
wait "$build"

capture "$out/callers-text.txt" tool query "$repo" callers insertEntry -l 10
capture "$out/callers-json.txt" tool query "$repo" callers insertEntry -l 5 -j
exit 0
