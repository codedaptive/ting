#!/bin/sh
# Stand-in tool adapter for the cleanup regression: the verbs of tool/tool.sh, answered without any tool. Every verb is
# logged, one line, to $FAKE_DIR/fake.log. Environment: FAKE_DIR (the sandbox folder); FAKE_INDEX_FAIL and
# FAKE_STOP_FAIL (set to any value: that verb fails); FAKE_STOP_FAIL_STATE (a state folder: stop fails only when
# PARITY_STATE is that folder, so one scenario's stop can fail while its run's stop succeeds); FAKE_STOP_SEES
# (colon-separated paths, logged as present or absent when stop runs); FAKE_HANG_VERB (that verb writes its pid to
# $FAKE_DIR/hold.pid and execs a 120 s sleep so signal tests can interrupt a waiting tool). Index also creates
# representative builder/server logs inside PARITY_STATE before a possible failure, without touching existing entries.
# FAKE_SKIP (space-separated neutral tool names; the adapter is never told a query's id, so it skips by tool): a
# query of a listed tool prints nothing on stdout, `fake: skipping <tool>` then `tessera: skipped: not served: <tool>`
# on stderr (the reason is the last line, as C1 has it), and exits 4, the adapter's skipped code.
# FAKE_BUILDER_HOLDS (any value): `open-dbs builder` names the database of the last call, as a builder that never
# closes it; otherwise it prints nothing. Each call appends the PARITY_IDLE_MS it saw to $FAKE_DIR/idle.log.
# FAKE_INDEX_SNAPSHOT (set to any value): before index creates .codegraph, append `index <repo>`, `files:`,
# `status:` and `sparse:` lines with their output to $FAKE_DIR/index-snapshot.log; files exclude .git and are sorted.
# cli (the tool's own CLI, unmapped) prints `{}`, a fake answer, and exits 0. The index lives as the fork's does:
# index-folder answers .codegraph and db-name codegraph.db.
set -u
verb=$2
shift 2
printf '%s%s\n' "$verb" "${*:+ $*}" >>"$FAKE_DIR/fake.log"
if [ "${FAKE_HANG_VERB:-}" = "$verb" ]; then echo $$ >"$FAKE_DIR/hold.pid"; exec sleep 120; fi

# seen <dir>: writes the job lines a builder logs for a root it has served, once per root.
seen() {
  grep -qxF "start cold-build $1" "$FAKE_DIR/jobs" 2>/dev/null && return 0
  for k in cold-build seed catch-up sync; do echo "start $k $1"; echo "end $k $1 ok"; done >>"$FAKE_DIR/jobs"
}

# Do not open an adversarial entry installed by a log regression, even a dangling link. Noclobber
# also refuses a collision at creation; the adapter only supplies logs absent from the state.
state_log() {
  [ -e "$PARITY_STATE/$1" ] || [ -L "$PARITY_STATE/$1" ] ||
    (set -C; printf '%s\n' "$2" >"$PARITY_STATE/$1")
}

case "$verb" in
  version) echo "fake 0" ;;
  db-name) echo codegraph.db ;;
  index-folder) echo .codegraph ;;
  index)
    if [ "${FAKE_INDEX_SNAPSHOT+x}" = x ]; then
      {
        printf 'index %s\nfiles:\n' "$1"
        (cd "$1" && find . -path ./.git -prune -o -type f -print | LC_ALL=C sort)
        echo 'status:'
        git -C "$1" status --porcelain 2>&1
        echo 'sparse:'
        git -C "$1" sparse-checkout list 2>&1
      } >>"$FAKE_DIR/index-snapshot.log"
    fi
    mkdir -p "$1/.codegraph" && : >"$1/.codegraph/codegraph.db" || exit 1
    state_log builder.log 'builder log: cold build' && state_log server.log 'server log: serving' || exit 1
    if [ -n "${FAKE_INDEX_FAIL:-}" ]; then echo "fake: index failed" >&2; exit 1; fi
    seen "$1" ;;
  sync) seen "$1" ;;
  query)
    case " ${FAKE_SKIP:-} " in
      *" $2 "*) printf 'fake: skipping %s\ntessera: skipped: not served: %s\n' "$2" "$2" >&2; exit 4 ;;
    esac
    seen "$1"; echo "fake answer to $*" ;;
  cli) echo "{}" ;;
  call)
    echo "$1" >"$FAKE_DIR/db-state"; echo "$1" >"$FAKE_DIR/last-call"
    echo "${PARITY_IDLE_MS-<unset>}" >>"$FAKE_DIR/idle.log"
    seen "$1"; echo "{}" ;;
  jobs) cat "$FAKE_DIR/jobs" 2>/dev/null; exit 0 ;;
  open-dbs)
    # The builder holds no database between jobs unless FAKE_BUILDER_HOLDS; it never touches the server's state.
    if [ "${1:-server}" = builder ]; then
      [ -n "${FAKE_BUILDER_HOLDS:-}" ] && [ -f "$FAKE_DIR/last-call" ] &&
        echo "$(cd "$(cat "$FAKE_DIR/last-call")" && pwd -P)/.codegraph/codegraph.db"
      exit 0
    fi
    # The database of the last call reads as open once: the next read consumes it (an idle close).
    if [ -f "$FAKE_DIR/db-state" ]; then
      d=$(cat "$FAKE_DIR/db-state")
      rm -f "$FAKE_DIR/db-state"
      echo "$(cd "$d" && pwd -P)/.codegraph/codegraph.db"
    fi ;;
  stop)
    for p in $(echo "${FAKE_STOP_SEES:-}" | tr : ' '); do
      if [ -e "$p" ]; then echo "stop-sees yes $p"; else echo "stop-sees no $p"; fi
    done >>"$FAKE_DIR/fake.log"
    if [ -n "${FAKE_STOP_FAIL:-}" ] || { [ -n "${FAKE_STOP_FAIL_STATE:-}" ] && [ "${PARITY_STATE:-}" = "$FAKE_STOP_FAIL_STATE" ]; }; then
      echo "fake: stop unproven" >&2; exit 1
    fi
    exit 0 ;;
  *) echo "fake: unknown verb $verb" >&2; exit 2 ;;
esac
