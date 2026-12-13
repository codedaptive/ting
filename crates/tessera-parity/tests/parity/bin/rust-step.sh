#!/bin/sh
# A Done drive's Rust step, run once as its own ccjin check so it leaves a receipt (under validation/jin/), and the
# one exit rule every done-*.sh maps its step's outcome through.
#
#   sh crates/tessera-parity/tests/parity/bin/rust-step.sh <name> <check-id> <log>
#
# From the repo root it runs `ccjin run --live <check-id>` with CARGO_TARGET_DIR unset and the caller's exported
# environment otherwise passed through (the step reads its evidence and verdict paths from it), its stdout and stderr
# to <log>. A command check whose filter matched no test still exits 0, so the step's summary line, a line starting
# `<name>: judged`, is the proof it ran. The last such line is printed on stdout and read for its counts: the failures
# (`<f> failed` in done-6 and done-9, `<f> FAIL` in the others) and `<n> NOT RUN` (done-4, 7, 13, 14 and 15). A step
# panics after its summary when anything FAILed, so a failed ccjin run with failures counted is a judged FAIL.
#
# Exit codes: 0 every verdict PASS; 4 the summary counts a failure; 6 no failure, but the summary counts something NOT
# RUN; 1 no summary line, or ccjin failed with no failure counted (the step broke): a line naming <log> and the log's
# last 20 lines go to stderr; 2 a usage error.
set -u
[ $# -eq 3 ] || { echo 'usage: bin/rust-step.sh <name> <check-id> <log>' >&2; exit 2; }
name=$1
check=$2
log=$3
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)

(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR ccjin run --live "$check") >"$log" 2>&1
rc=$?
broke() { echo "$name: $1; see $log" >&2; tail -20 "$log" >&2; exit 1; }
summary=$(grep "^$name: judged" "$log" | tail -1)
if [ -z "$summary" ]; then
  [ "$rc" -eq 0 ] || broke 'the Rust step failed'
  broke 'the Rust step did not run'
fi
echo "$summary"
# The counts: the number before `failed` or `FAIL`, and before `NOT RUN`; 0 when the form has none.
set -- $(printf '%s\n' "$summary" | awk '{
  f = 0; n = 0
  for (i = 2; i <= NF; i++) { t = $i; sub(/[,;]$/, "", t); if (t == "failed" || t == "FAIL") f = $(i - 1); if (t == "NOT") n = $(i - 1) }
  print f, n }')
[ "$1" = 0 ] || exit 4
[ "$rc" -eq 0 ] || broke 'the Rust step failed after its summary'
[ "$2" = 0 ] || exit 6
exit 0
