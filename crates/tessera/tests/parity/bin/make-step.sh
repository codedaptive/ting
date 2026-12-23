#!/bin/sh
set -u
[ $# -eq 1 ] || { echo 'usage: bin/make-step.sh <check-id>' >&2; exit 2; }
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)

path=$(awk -F '"' -v check="$1" '
  /^\[\[check\]\]/ { selected = 0 }
  /^id[[:space:]]*=/ { selected = ($2 == check) }
  selected && /^run[[:space:]]*=/ {
    n = split($2, words, " ")
    if (words[n] ~ /^([a-zA-Z_][a-zA-Z0-9_]*::)+entry::harness_[a-zA-Z0-9_]+$/) print words[n]
    exit
  }
' "$PARITY_DIR/jin.toml")
[ -n "$path" ] || { echo "make-step: no harness check $1 in jin.toml" >&2; exit 2; }
file=$(printf '%s\n' "${path%::entry::harness_*}" | sed 's|::|/|g').rs

cd "$REPO_ROOT" || exit 1
env -u CARGO_TARGET_DIR make zone-test-one ZONE_TEST_ONE_FLAGS= ZONE_JOB_WAIT=0 \
  "DIR=crates/tessera/tests/parity/$file" GROUP=integration CLASS=dev \
  "CARGO_TEST_ARGS=$path -- --ignored --exact --nocapture" || exit 1
