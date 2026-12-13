#!/bin/sh
# Test-only ps stand-in for stop-diagnostics adapter cases. Every call appends its arguments
# (pid and ps flags only) as one line to $SNAP_DIAG_DIR/calls. Mode canned prints $SNAP_DIAG_DIR/stdout and stderr and
# exits with $SNAP_DIAG_DIR/status. Mode timeout execs a 30 s sleep so a timeout kill reaches sleep itself. Mode
# target gives the canned answer only to lookups of $SNAP_DIAG_FAIL_PID, and only once $SNAP_DIAG_MARK exists; every
# other lookup execs the real ps. A hold.<invocation> file also execs a 30 s sleep for the preload-numbered
# SNAP_DIAG_INVOCATION; the call log cannot supply that number reliably because a capped child may die before logging.
# A delay file sleeps for its number of seconds after logging, simulating a slow response before the hold check or answer.
printf 'call %s\n' "$*" >> "$SNAP_DIAG_DIR/calls"
if [ -e "$SNAP_DIAG_DIR/delay" ]; then
  sleep "$(cat "$SNAP_DIAG_DIR/delay")"
fi
if [ -n "$SNAP_DIAG_INVOCATION" ] && [ -e "$SNAP_DIAG_DIR/hold.$SNAP_DIAG_INVOCATION" ]; then
  exec sleep 30
fi
case "$SNAP_DIAG_MODE" in
  timeout) exec sleep 30 ;;
  target)
    case " $* " in
      *" -p $SNAP_DIAG_FAIL_PID "*) [ -e "$SNAP_DIAG_MARK" ] || exec /bin/ps "$@" ;;
      *) exec /bin/ps "$@" ;;
    esac ;;
esac
cat "$SNAP_DIAG_DIR/stdout"
cat "$SNAP_DIAG_DIR/stderr" >&2
exit "$(cat "$SNAP_DIAG_DIR/status")"
