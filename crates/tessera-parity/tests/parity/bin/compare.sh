#!/bin/sh
# The comparer, run on two answer sets (folders of <tool>/<id>.txt): prints one entry per difference, by tool and
# query, and exits non-zero when there is any. Runs the Rust comparer through `ccjin run --live tessera-parity-compare`,
# which records the comparison as a receipt under validation/jin/. The step's output goes to a temporary log and is
# printed to stdout only after the step ends; a run whose output has no `parity: ` summary line did not finish the step
# and exits 1.
#
#   crates/tessera-parity/tests/parity/bin/compare.sh [LEFT] [RIGHT]
#
# LEFT defaults to the fork's MCP goldens (crates/tessera-parity/tests/parity/golden/fork-mcp), RIGHT to PARITY_WORK/answers/tessera.
# With the default LEFT, PARITY_LEFT_CLI names the fork's CLI goldens (golden/fork): a row Tessera answers and the
# MCP set does not, that is a row the MCP set skips or a row of a CLI-only tool (cli_only.tsv), is compared with
# those; any other missing MCP answer stays a difference. An explicit LEFT is compared alone, so PARITY_LEFT_CLI is unset
# even when the caller's environment sets it.
# With PARITY_BURNDOWN set the run is counted: its row names TESSERA_COMMIT, and TESSERA_BIN must be a release build
# (require_release_bin, bin/lib.sh; the commit itself is not checked); otherwise compare exits 3 before the comparison.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
. "$PARITY_DIR/bin/lib.sh"
if [ -n "${PARITY_BURNDOWN:-}" ]; then require_release_bin compare || exit $?; fi
export CORPUS_COMMIT
# Report destinations and the binary identity must reach the recorded Rust step unchanged.
export PARITY_REPORT PARITY_BURNDOWN TESSERA_COMMIT
unset PARITY_LEFT_CLI
if [ -z "${1:-}" ]; then
  PARITY_LEFT_CLI=$PARITY_DIR/golden/fork
  export PARITY_LEFT_CLI
fi
left=${1:-$PARITY_DIR/golden/fork-mcp}
right=${2:-$PARITY_WORK/answers/tessera}
for d in "$left" "$right"; do
  [ -d "$d" ] || { echo "compare: no answer set at $d" >&2; exit 2; }
done
# Absolute before the cd: a relative LEFT or RIGHT names a folder from the caller's directory, not the repo root.
left_abs=$(cd "$left" && pwd); right_abs=$(cd "$right" && pwd)
# ccjin --live sends the step's output to stderr; the log takes both streams and cat keeps the difference lines on
# this script's stdout.
log=$(mktemp) || exit 1
trap 'rm -f "$log"' EXIT
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_LEFT="$left_abs" PARITY_RIGHT="$right_abs" \
  ccjin run --live tessera-parity-compare) >"$log" 2>&1
rc=$?
cat "$log"
# A command check whose filter matched no test still exits 0, so a run without the summary line is a failure.
grep -q '^parity: ' "$log" || { echo "compare: the compare step did not run (no 'parity: ' line)" >&2; exit 1; }
exit "$rc"
