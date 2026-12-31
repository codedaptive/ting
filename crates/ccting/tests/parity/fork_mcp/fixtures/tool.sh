#!/bin/sh
# MCP query responses; every other verb stays with cleanup's adapter.
set -u
if [ "$2" != mcp-query ]; then
  exec sh "$0.cleanup" "$@"
fi
verb=$2
shift 2
printf '%s%s\n' "$verb" "${*:+ $*}" >>"$FAKE_DIR/fake.log"
if [ "${FAKE_HANG_VERB:-}" = "$verb" ]; then echo $$ >"$FAKE_DIR/hold.pid"; exec sleep 120; fi

# Cleanup's adapter has no unlogged entry point for seen, so repeat its job writer
# rather than delegate to sync, which would add an extra verb to fake.log.
seen() {
  grep -qxF "start cold-build $1" "$FAKE_DIR/jobs" 2>/dev/null && return 0
  for k in cold-build seed catch-up sync; do echo "start $k $1"; echo "end $k $1 ok"; done >>"$FAKE_DIR/jobs"
}

case " ${FAKE_SKIP:-} " in
  *" $2 "*) printf 'fork: skipped: no MCP tool: %s\n' "$2" >&2; exit 4 ;;
esac
seen "$1"
echo "fake answer to $*"
