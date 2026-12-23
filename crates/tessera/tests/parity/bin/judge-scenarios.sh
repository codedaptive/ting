#!/bin/sh
#   crates/tessera/tests/parity/bin/judge-scenarios.sh [LEFT] [RIGHT]
#
# LEFT defaults to the fork's golden scenarios (crates/tessera/tests/parity/golden/fork/scenarios), RIGHT to
# PARITY_WORK/answers/tessera/scenarios. PARITY_SIDE names the right side in the output (default tessera).
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
export PARITY_SIDE
left=${1:-$PARITY_DIR/golden/fork/scenarios}
right=${2:-$PARITY_WORK/answers/tessera/scenarios}
for d in "$left" "$right"; do
  [ -d "$d" ] || { echo "judge-scenarios: no scenarios folder at $d" >&2; exit 2; }
done
# Absolute before the cd: a relative LEFT or RIGHT names a folder from the caller's directory, not the repo root.
left_abs=$(cd "$left" && pwd); right_abs=$(cd "$right" && pwd)
log=$(mktemp) || exit 1
trap 'rm -f "$log"' EXIT
PARITY_SCENARIOS_LEFT="$left_abs" PARITY_SCENARIOS_RIGHT="$right_abs" \
  sh "$PARITY_DIR/bin/make-step.sh" tessera-parity-scenarios >"$log" 2>&1
rc=$?
cat "$log"
grep -q '^scenarios: ' "$log" || { echo "judge-scenarios: the scenarios step did not run (no 'scenarios: ' line)" >&2; exit 1; }
exit "$rc"
