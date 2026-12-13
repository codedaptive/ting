# Scenario step helpers, sourced by bin/lib.sh (uses its tool and yes_no). A step the side's adapter cannot answer
# exits 4 with its reason as the last stderr line (`<side>: skipped: <reason>`); the transcript then says
# `not run: <reason>` instead of an answer, and a verdict that depends on that step says it too.
# shellcheck shell=sh

# skip_reason <stderr-file>: the file's last line without the adapter's `tessera: skipped: ` or `fork: skipped: `.
skip_reason() {
  _sr=$(tail -n 1 "$1")
  _sr=${_sr#tessera: skipped: }
  printf '%s\n' "${_sr#fork: skipped: }"
}

# answer [-q] <command...>: runs the command on a closed stdin; its stdout passes through (-q discards it) and its
# stderr passes through. On exit 4 prints `not run: <reason>` and sets STEP_SKIPPED to the reason; otherwise clears
# STEP_SKIPPED. Returns the command's exit code.
answer() {
  _ans_q=
  if [ "$1" = -q ]; then _ans_q=1; shift; fi
  _ans_err=$(mktemp) || return 1
  if [ -n "$_ans_q" ]; then "$@" </dev/null >/dev/null 2>"$_ans_err"; else "$@" </dev/null 2>"$_ans_err"; fi
  _ans_rc=$?
  cat "$_ans_err" >&2
  STEP_SKIPPED=
  if [ "$_ans_rc" = 4 ]; then
    STEP_SKIPPED=$(skip_reason "$_ans_err")
    echo "not run: $STEP_SKIPPED"
  fi
  rm -f "$_ans_err"
  return "$_ans_rc"
}

# answer_exit [-q] <command...>: answer, then `exit <code>` unless the step was not run. Returns the command's code.
answer_exit() {
  answer "$@"
  _ans_rc=$?
  [ "$_ans_rc" = 4 ] || echo "exit $_ans_rc"
  return "$_ans_rc"
}

# verdict <label> <command...>: `<label>: yes|no` from the command (its output discarded), or, when the step before
# it was not run, `<label>: not run: <reason>` without running the command. Either way STEP_SKIPPED is consumed.
verdict() {
  _v_label=$1; shift
  if [ -n "${STEP_SKIPPED:-}" ]; then
    echo "$_v_label: not run: $STEP_SKIPPED"
    STEP_SKIPPED=
    return 0
  fi
  echo "$_v_label: $(yes_no "$@")"
}

# index_or_stop <dir>: indexes the dir with all output discarded and prints `exit <code>`. A failure ends the
# scenario with that code; a skip (exit 4) ends it with 0 after `scenario not run: <reason>`, since every later step
# needs the index.
index_or_stop() {
  _ix_err=$(mktemp) || exit 1
  tool index "$1" >/dev/null 2>"$_ix_err"
  _ix_rc=$?
  _ix_reason=$(skip_reason "$_ix_err")
  rm -f "$_ix_err"
  if [ "$_ix_rc" = 4 ]; then
    echo "scenario not run: $_ix_reason"
    exit 0
  fi
  echo "exit $_ix_rc"
  [ "$_ix_rc" = 0 ] || exit "$_ix_rc"
}
