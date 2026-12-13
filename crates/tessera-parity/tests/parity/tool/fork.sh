#!/bin/sh
# The `fork` side of the tool adapter (tool/tool.sh): the TypeScript fork's built CLI at PARITY_FORK.
#
# Environment (tool/tool.sh documents each): PARITY_FORK, PARITY_STATE, PARITY_HOME; optional PARITY_IDLE_MS and
# PARITY_COLD_BUILD_DELAY_MS, read by the machine server and builder when the first call of a state dir starts them.
# Every process gets the sandbox HOME, its own state dir (so it never joins the live server on this machine), no
# telemetry, no update check and no colour, as the fork's own gates run it.
set -u
here=$(cd "$(dirname "$0")" && pwd)
# The index database's file name and its folder (the db-name and index-folder verbs), facts of the fork that need no
# build or environment.
db_name=codegraph.db
case "${1:-}" in
  db-name) echo "$db_name"; exit 0 ;;
  index-folder) echo .codegraph; exit 0 ;;
esac
: "${PARITY_FORK:?set PARITY_FORK to the built fork checkout}"
: "${PARITY_STATE:?set PARITY_STATE to an absolute state dir}"
: "${PARITY_HOME:?set PARITY_HOME to a sandbox HOME}"
bin="$PARITY_FORK/dist/bin/codegraph.js"
[ -f "$bin" ] || { echo "fork: not built at $PARITY_FORK (run bin/prepare-fork.sh)" >&2; exit 3; }

fork_env() {
  exec env HOME="$PARITY_HOME" CODEGRAPH_STATE_DIR="$PARITY_STATE" CODEGRAPH_TELEMETRY=0 DO_NOT_TRACK=1 \
    CODEGRAPH_NO_UPDATE_CHECK=1 CODEGRAPH_ALLOW_UNSAFE_NODE=1 NO_COLOR=1 \
    ${PARITY_IDLE_MS:+CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS=$PARITY_IDLE_MS} \
    ${PARITY_COLD_BUILD_DELAY_MS:+CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS=$PARITY_COLD_BUILD_DELAY_MS} \
    "$@"
}

# The pid in a JSON pid file (<state>/server.pid, <state>/builder.pid), or nothing.
pid_of() {
  [ -f "$1" ] && node -e 'try{const p=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).pid;if(typeof p==="number")console.log(p)}catch{}' "$1"
}

verb=${1:-}; [ $# -gt 0 ] && shift
case "$verb" in
  version)
    echo "fork $(git -C "$PARITY_FORK" rev-parse --short=8 HEAD)" ;;
  cli)
    dir=$1; shift
    cd "$dir" && fork_env node "$bin" "$@" ;;
  index)
    cd "$1" && fork_env node "$bin" init -y . ;;
  sync)
    cd "$1" && fork_env node "$bin" sync . ;;
  query)
    # The neutral tool names are the MCP tools' (codegraph_<name>) or the CLI command's own; two have another CLI
    # name: search is `query`, and cli-explore is `explore` (named apart from the MCP explore rows' answers).
    dir=$1; name=$2; shift 2
    case "$name" in
      search) name=query ;;
      cli-explore) name=explore ;;
    esac
    cd "$dir" && fork_env node "$bin" "$name" "$@" ;;
  mcp-query)
    fork_env node "$here/fork_mcp_query.mjs" "$@" ;;
  call)
    # The neutral name is the fork's MCP tool codegraph_<name>, as fork_mcp_query.mjs names it.
    fork_env node "$here/mcp-call.mjs" "$1" "codegraph_$2" "$3" node "$bin" ;;
  jobs)
    # builder.log job lines without their timestamp: "<start|end> <kind> <root>[ ok|failed[: msg]]".
    log="$PARITY_STATE/builder.log"
    [ -f "$log" ] && sed -nE 's/^[^ ]+ job (start|end) /\1 /p' "$log" ;;
  open-dbs)
    # The index databases the machine server (no argument, or `server`) or the builder holds open, sorted.
    case "${1:-server}" in
      server|builder) pid=$(pid_of "$PARITY_STATE/${1:-server}.pid") ;;
      *) echo "fork: open-dbs takes server or builder" >&2; exit 2 ;;
    esac
    [ -n "$pid" ] && lsof -p "$pid" -Fn 2>/dev/null | awk -v s="/$db_name" \
      'substr($0, 1, 1) == "n" && substr($0, length($0) - length(s) + 1) == s { print substr($0, 2) }' | sort -u ;;
  stop)
    # Bounded identity checks and observed exits, not a best-effort signal or a daemon CLI acknowledgement.
    if [ "$#" -ne 0 ]; then
      [ "$#" -eq 2 ] && [ "$1" = --test-clock ] || {
        echo "fork: stop accepts only --test-clock <module path>" >&2; exit 2;
      }
    fi
    fork_env node "$here/stop_owned.mjs" "$@" ;;
  *)
    echo "fork: unknown verb '$verb' (tool/tool.sh lists them)" >&2; exit 2 ;;
esac
