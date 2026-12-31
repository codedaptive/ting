#!/bin/sh
# Test wrapper for the tool-log regressions, installed as the sandbox's tool/tool.sh in front of the stand-in adapter
# (logs_stand_in.sh, a copy of fake_tool.sh). Its index verb writes the fork's log layout inside the run's state folder,
# builder.log and server.log directly under PARITY_STATE, before the stand-in can fail the index, then applies the
# adversary named by LOGS_ADVERSARY. Its stop verb first logs what it observes at each path (file, hardlink, link,
# folder or absent), before any cleanup can remove them, then runs the stand-in's stop. Every other verb, version
# included, goes straight to the stand-in, so nothing here creates a path before the run's exclusive creation.
# LOGS_ADVERSARY (empty: plain logs): source-link, source-hardlink and source-dir spoil a log source; server-link
# makes server.log a link; dest-link makes the artifact folder run/tool-logs a link; dest-exists puts a prior
# builder.log in it; dest-foreign puts another run's notes.txt in it; dest-empty/dest-file reserve its name.
# source-fifo supplies a nonregular log; extra-log supplies another role's log and a rotation. At stop, state-link,
# ancestor-link and root-replaced change an ownership boundary after the pre-stop check. Copy/proof faults use the
# separate cleanup-only logs_archive_fault.cjs preload. LOGS_OUTSIDE is a folder outside the run.
set -u
kind() {
  if [ -L "$1" ]; then echo link
  elif [ -p "$1" ]; then echo fifo
  elif [ -d "$1" ]; then echo folder
  elif [ ! -e "$1" ]; then echo absent
  elif [ "$(ls -ld "$1" | awk '{print $2}')" -gt 1 ]; then echo hardlink
  else echo file
  fi
}
case "${2:-}" in
  index)
    run=$(dirname "$PARITY_STATE")
    victim="${LOGS_OUTSIDE:-}/victim.log"
    printf 'builder log: cold build\n' >"$PARITY_STATE/builder.log"
    printf 'server log: serving\n' >"$PARITY_STATE/server.log"
    case "${LOGS_ADVERSARY:-}" in
      source-link) rm -f "$PARITY_STATE/builder.log" && ln -s "$victim" "$PARITY_STATE/builder.log" ;;
      source-hardlink) rm -f "$PARITY_STATE/builder.log" && ln "$victim" "$PARITY_STATE/builder.log" ;;
      source-dir) rm -f "$PARITY_STATE/server.log" && mkdir "$PARITY_STATE/server.log" ;;
      source-fifo) rm -f "$PARITY_STATE/server.log" && mkfifo "$PARITY_STATE/server.log" ;;
      extra-log) printf 'watcher log: synced\n' >"$PARITY_STATE/watcher.log" &&
        printf 'builder log: prior build\n' >"$PARITY_STATE/builder.log.1" ;;
      server-link) rm -f "$PARITY_STATE/server.log" && ln -s "$victim" "$PARITY_STATE/server.log" ;;
      dest-link) ln -s "${LOGS_OUTSIDE:-}" "$run/tool-logs" ;;
      dest-exists) mkdir "$run/tool-logs" && printf 'prior\n' >"$run/tool-logs/builder.log" ;;
      dest-foreign) mkdir "$run/tool-logs" && printf 'a previous run notes\n' >"$run/tool-logs/notes.txt" ;;
      dest-empty) mkdir "$run/tool-logs" ;;
      dest-file) printf 'prior folder entry\n' >"$run/tool-logs" ;;
    esac ;;
  stop)
    run=$(dirname "$PARITY_STATE")
    for p in "$PARITY_STATE/builder.log" "$PARITY_STATE/server.log" "$run/tool-logs" \
      "$run/tool-logs/builder.log" "$run/tool-logs/notes.txt" "$PARITY_STATE/watcher.log" \
      "$PARITY_STATE/builder.log.1"; do
      printf 'observed %s %s\n' "${p#"$run"/}" "$(kind "$p")" >>"$FAKE_DIR/fake.log"
    done
    # Replace boundaries only after own_run's pre-stop check, so clean must check them again.
    case "${LOGS_ADVERSARY:-}" in
      state-link) mv "$PARITY_STATE" "$run/saved-state" && ln -s "$run/saved-state" "$PARITY_STATE" ;;
      ancestor-link) mv "$(dirname "$run")" "$LOGS_OUTSIDE/held-runs" &&
        ln -s "$LOGS_OUTSIDE/held-runs" "$(dirname "$run")" ;;
      root-replaced) mv "$run" "$run-held" && mkdir "$run" &&
        mkdir "$run/state" "$run/home" "$run/repo" && printf 'foreign run\n' >"$run/foreign.txt" ;;
    esac ;;
esac
exec sh "$(dirname "$0")/logs_stand_in.sh" "$@"
