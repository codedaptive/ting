#!/bin/sh
# The Tessera adapter validates the selected build before doing work, then delegates bounded botlink and CLI calls
# and lifecycle polling to Node. Its sandbox environment keeps the parity run away from the machine's live state.
set -u
# The index database and its folder (the db-name and index-folder verbs) are answered without running a build.
case "${1:-}" in
  db-name) echo ccting.db; exit 0 ;;
  index-folder) echo .ccting; exit 0 ;;
esac
if [ -z "${TESSERA_BIN:-}" ] || [ ! -f "$TESSERA_BIN" ] || [ ! -x "$TESSERA_BIN" ]; then
  echo "tessera: not built" >&2
  exit 3
fi
case "${1:-}" in
  jobs|open-dbs) echo "tessera: skipped: not served: $1" >&2; exit 4 ;;
esac
: "${PARITY_HOME:?set PARITY_HOME to a sandbox HOME}"
: "${PARITY_STATE:?set PARITY_STATE to an absolute state dir}"
here=$(cd "$(dirname "$0")" && pwd)
# The builder reads its exit grace once at its start, from the env of the call that starts the server
# (crates/builder-process/src/builder_process/builder_process_options_new.rs:73): 0 lets it exit at stop instead of
# after its 30 s grace. It matters to the server-driven runs whose server starts a builder; `init` starts none, so it
# is inert there.
# XDG_CONFIG_HOME puts Ting's config, the tokens-saved off switch in it included, under the sandbox HOME.
# CODETEAM_SESSION is removed: it would turn the tokens-saved line on and name the session in Ting's savings record
# (server spec rules 24, 27, 28 and 30). So is CCTING_TOKENS_SAVED, which would turn the line on (rule 27).
exec env -u CODETEAM_SESSION -u CCTING_TOKENS_SAVED HOME="$PARITY_HOME" XDG_CONFIG_HOME="$PARITY_HOME/.config" NO_COLOR=1 DO_NOT_TRACK=1 \
  CCTING_STATE_DIR="$PARITY_STATE" CCTING_TELEMETRY=0 CCTING_NO_UPDATE_CHECK=1 CCTING_BUILDER_EXIT_GRACE_MS=0 \
  node "$here/tessera_run.mjs" "$@"
