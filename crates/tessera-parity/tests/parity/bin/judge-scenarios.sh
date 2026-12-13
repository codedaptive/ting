#!/bin/sh
# The scenario judge, run on two scenario folders (<name>.txt transcripts): prints each scenario's verdict tally and
# the verdicts that are different, not run or missing, and exits non-zero when any is different or missing. Runs the
# Rust judge through `ccjin run --live tessera-parity-scenarios`, which records the judgement as a receipt under
# validation/jin/. The step's output goes to a temporary log and is printed to stdout only after the step ends; a run
# whose output has no `scenarios: ` summary line did not finish the step and exits 1.
#
#   crates/tessera-parity/tests/parity/bin/judge-scenarios.sh [LEFT] [RIGHT]
#
# LEFT defaults to the fork's golden scenarios (crates/tessera-parity/tests/parity/golden/fork/scenarios), RIGHT to
# PARITY_WORK/answers/tessera/scenarios. PARITY_SIDE names the right side in the output (default tessera).
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
. "$PARITY_DIR/harness.conf"
export PARITY_SIDE
left=${1:-$PARITY_DIR/golden/fork/scenarios}
right=${2:-$PARITY_WORK/answers/tessera/scenarios}
for d in "$left" "$right"; do
  [ -d "$d" ] || { echo "judge-scenarios: no scenarios folder at $d" >&2; exit 2; }
done
# Absolute before the cd: a relative LEFT or RIGHT names a folder from the caller's directory, not the repo root.
left_abs=$(cd "$left" && pwd); right_abs=$(cd "$right" && pwd)
# ccjin --live sends the step's output to stderr; the log takes both streams and cat keeps the verdict lines on this
# script's stdout.
log=$(mktemp) || exit 1
trap 'rm -f "$log"' EXIT
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_SCENARIOS_LEFT="$left_abs" PARITY_SCENARIOS_RIGHT="$right_abs" \
  ccjin run --live tessera-parity-scenarios) >"$log" 2>&1
rc=$?
cat "$log"
# A command check whose filter matched no test still exits 0, so a run without the summary line is a failure.
grep -q '^scenarios: ' "$log" || { echo "judge-scenarios: the scenarios step did not run (no 'scenarios: ' line)" >&2; exit 1; }
exit "$rc"
