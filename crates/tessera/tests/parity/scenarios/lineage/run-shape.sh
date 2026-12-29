#!/bin/sh
set -u
[ "$#" = 4 ] || exit 2
[ -n "$4" ] || { echo "run-shape: the answers argument is empty" >&2; exit 2; }
start=$(date +%s)
PARITY_DIR=$(cd "$(dirname "$0")/../.." && pwd)
SIDE=tessera
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/scenarios/lineage/clone.sh"
. "$PARITY_DIR/scenarios/lineage/cases.sh"
. "$PARITY_DIR/scenarios/lineage/head_cases.sh"
. "$PARITY_DIR/scenarios/lineage/rss.sh"
. "$PARITY_DIR/scenarios/lineage/level_compare.sh"
. "$PARITY_DIR/scenarios/lineage/storage.sh"
. "$PARITY_DIR/scenarios/lineage/given.sh"
. "$PARITY_DIR/scenarios/lineage/fresh.sh"
. "$PARITY_DIR/scenarios/lineage/ready.sh"
. "$PARITY_DIR/scenarios/lineage/depth.sh"
. "$PARITY_DIR/scenarios/lineage/index_levels.sh"
. "$PARITY_DIR/scenarios/lineage/absolute_folder.sh"
. "$PARITY_DIR/scenarios/lineage/run_folders.sh"
corpus=$1; shape=$2; run_dir=$3; out="$4/$1-$2"
facts="$out/facts.tsv"
sparse_reference=${PARITY_SPARSE_REFERENCE:-full}
case "$sparse_reference" in
  cone|full) ;;
  *) echo "run-shape: PARITY_SPARSE_REFERENCE must be cone or full" >&2; exit 2 ;;
esac
lineage_stop=${PARITY_LINEAGE_STOP:-}
case "$lineage_stop" in
  ''|sparse-set|levels) ;;
  *) echo "run-shape: PARITY_LINEAGE_STOP must be empty, sparse-set or levels" >&2; exit 2 ;;
esac
case "$corpus" in
  moot) narrow=apps/mootx01/Sources/MootInstallerCore; wide=apps/mootx01/Sources/mootx01 ;;
  ting) narrow=crates/name-segments; wide=crates/fts-tokens ;;
  large)
    narrow=${LARGE_NARROW-}; wide=${LARGE_WIDE-}
    [ -n "$narrow" ] || { echo "run-shape: LARGE_NARROW is unset or empty" >&2; exit 2; }
    [ -n "$wide" ] || { echo "run-shape: LARGE_WIDE is unset or empty" >&2; exit 2; } ;;
  *) echo "unknown corpus: $corpus" >&2; exit 2 ;;
esac
set -f
row=$(awk -F '\t' -v shape="$shape" '!/^#/ && $1 == shape {print $2, $3}' "$PARITY_DIR/scenarios/lineage/shapes.tsv")
[ -n "$row" ] || { echo "unknown shape: $shape" >&2; exit 2; }
set -- $row
layout=$1; shift
label=$#; last=$((label - 1))

run_folder=$(absolute_folder "$run_dir") || cannot_resolve_folder "$run_dir"
run_dir=$run_folder
clone="$run_dir/clone"; expected="$run_dir/expected"
check_run_folders "$run_dir"
answers_not_made=73

make_answers() {
  mkdir -p "$(dirname "$out")" && mkdir "$out" || exit "$answers_not_made"
  fact "$facts" corpus "$corpus"; fact "$facts" shape "$shape"; fact "$facts" layout "$layout"; fact "$facts" shape_levels "$label"
  [ "$layout" != sparse ] || fact "$facts" sparse_reference "$sparse_reference"
  [ -z "$lineage_stop" ] || fact "$facts" lineage_stop "$lineage_stop"
  fact "$facts" run_id "$(date -u +%Y%m%dT%H%M%SZ)-$corpus-$shape"
}

broke() {
  fact "$facts" broke "$stage: $1"
  echo "$stage: $1" >&2
  rss_abandon
  fresh_abandon
  exit 1
}

time_stage() {
  stage=$1; shift
  since=$(date +%s)
  "$@" || broke "exit $?"
  fact "$facts" "seconds_$stage" "$(( $(date +%s) - since ))"
}

probe() {
  target=$1; shift
  capture "$target" tool "$@"
  storage_sample
  [ -s "$target" ] || broke "capture $target"
}

run() {
  [ "$layout" != given ] || given_setup
  make_answers
  stage=setup
  case $(uname) in Darwin) stat_flag=-f; stat_fmt=%z ;; *) stat_flag=-c; stat_fmt=%s ;; esac
  side_env "$run_dir"
  require_tool
  own_run "$run_dir" clone levels expected views
  make_side_dirs || broke 'side directories'
  export CCTING_WATCH=vcs
  fact "$facts" watch "$CCTING_WATCH"
  if [ "$layout" = given ]; then
    branches=$(given_branches) || broke 'read the branches'
  else
    branches=$(printf 'lineage-%s ' "$@")
  fi
  fact "$facts" branches "$branches"
  version=$("$TESSERA_BIN" version) || broke 'version'
  fact "$facts" ting_version "$(printf '%s\n' "$version" | head -n 1)"
  if [ "$layout" = given ]; then
    given_first_level
    given_levels
  else
    git_levels "$@"
  fi
  fact "$facts" seconds_first_answer "$(( $(date +%s) - start ))"
  fact "$facts" ting_root "$deep"; fact "$facts" expected_root "$expected"
  if [ "$label" -gt 8 ]; then
    fact "$facts" depth_read refused
    guidance
    ninth_after
  else
    fact "$facts" depth_read index-state; fact "$facts" levels "$depth"
    [ "$lineage_stop" = sparse-set ] || fresh_worktree
    [ "$lineage_stop" = sparse-set ] || compare_levels
    [ "$lineage_stop" = levels ] || compare
  fi
  rss_stop "$label"
  sizes
  [ "$layout" = given ] || storage_removed
  fact "$facts" seconds_total "$(( $(date +%s) - start ))"
}

(run "$@")
rc=$?
case "$rc" in 0|2) exit "$rc" ;; "$answers_not_made") exit 1 ;; esac
stage=run
grep -q '^broke[[:space:]]' "$out/facts.tsv" || broke "setup or cleanup exit $rc"
exit 1
