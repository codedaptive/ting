#!/bin/sh
set -u
[ $# -eq 3 ] || { echo 'usage: bin/rust-step.sh <name> <check-id> <log>' >&2; exit 2; }
name=$1
check=$2
log=$3
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)

sh "$PARITY_DIR/bin/make-step.sh" "$check" >"$log" 2>&1
rc=$?
broke() { echo "$name: $1; see $log" >&2; tail -20 "$log" >&2; exit 1; }
summary=$(grep "^$name: judged" "$log" | tail -1)
if [ -z "$summary" ]; then
  [ "$rc" -eq 0 ] || broke 'the Rust step failed'
  broke 'the Rust step did not run'
fi
echo "$summary"
set -- $(printf '%s\n' "$summary" | awk '{
  f = 0; n = 0
  for (i = 2; i <= NF; i++) { t = $i; sub(/[,;]$/, "", t); if (t == "failed" || t == "FAIL") f = $(i - 1); if (t == "NOT") n = $(i - 1) }
  print f, n }')
[ "$1" = 0 ] || exit 4
[ "$rc" -eq 0 ] || broke 'the Rust step failed after its summary'
[ "$2" = 0 ] || exit 6
exit 0
