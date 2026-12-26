#!/bin/sh
set -u
[ "$#" = 4 ] || exit 2
start=$(date +%s)
PARITY_DIR=$(cd "$(dirname "$0")/../.." && pwd)
SIDE=tessera
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/scenarios/lineage/cases.sh"
. "$PARITY_DIR/scenarios/lineage/rss.sh"
. "$PARITY_DIR/scenarios/lineage/level_compare.sh"
. "$PARITY_DIR/scenarios/lineage/storage.sh"
. "$PARITY_DIR/scenarios/lineage/given.sh"
. "$PARITY_DIR/scenarios/lineage/fresh.sh"
. "$PARITY_DIR/scenarios/lineage/ready.sh"
. "$PARITY_DIR/scenarios/lineage/depth.sh"
. "$PARITY_DIR/scenarios/lineage/index_levels.sh"
corpus=$1; shape=$2; run_dir=$3; out="$4/$1-$2"
facts="$out/facts.tsv"
clone="$run_dir/clone"; expected="$run_dir/expected"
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
answers_not_made=73

make_answers() {
  mkdir -p "$(dirname "$out")" && mkdir "$out" || exit "$answers_not_made"
  fact "$facts" corpus "$corpus"; fact "$facts" shape "$shape"; fact "$facts" layout "$layout"; fact "$facts" shape_levels "$label"
  case "$layout" in
    sparse) fact "$facts" sparse_reference "$sparse_reference" ;;
    given) fact "$facts" sparse_reference level-1-cone ;;
  esac
  [ -z "$lineage_stop" ] || fact "$facts" lineage_stop "$lineage_stop"
  fact "$facts" run_id "$(date -u +%Y%m%dT%H%M%SZ)-$corpus-$shape"
}

broke() {
  fact "$facts" broke "$stage: $1"
  echo "$stage: $1" >&2
  rss_abandon
  exit 1
}

time_stage() {
  stage=$1; shift
  since=$(date +%s)
  "$@" || broke "exit $?"
  fact "$facts" "seconds_$stage" "$(( $(date +%s) - since ))"
}

commit() {
  git -C "$1" -c user.name=parity -c user.email=parity@localhost -c commit.gpgsign=false commit -q -m "$2"
}

add_symbol() {
  file="parity-lineage/Level$2.swift"
  printf 'func parityLineage%s() -> Int { %s }\n' "$2" "$3" >"$1/$file" &&
    git -C "$1" add "$file" && commit "$1" "level $2"
}

make_clone() {
  case "$corpus" in
    moot) clone_corpus "$clone" ;;
    ting) clone_pinned "$PARITY_WORK/corpus-ting" "$TING_CORPUS_COMMIT" "$clone" ;;
    large) clone_pinned "$PARITY_WORK/corpus-large" "$LARGE_CORPUS_COMMIT" "$clone" --no-hardlinks ;;
  esac || return 1
  git -C "$clone" checkout -q -b lineage-develop && mkdir "$clone/parity-lineage" && add_symbol "$clone" 0 0
}

sparse() {
  [ "$layout" = plain ] || git -C "$1" sparse-checkout set --cone "$narrow" parity-lineage
}

cone_expected() {
  [ "$layout" = sparse ] && [ "$sparse_reference" = cone ]
}

sparse_facts() {
  fact "$facts" "sparse_config_level_$1" "core.sparseCheckout=$(git -C "$deep" config --get core.sparseCheckout) core.sparseCheckoutCone=$(git -C "$deep" config --get core.sparseCheckoutCone)"
  patterns=$(git -C "$deep" rev-parse --git-path info/sparse-checkout) || broke 'find the sparse-checkout file'
  case "$patterns" in /*) ;; *) patterns="$deep/$patterns" ;; esac
  patterns=$(paste -s -d ' ' - <"$patterns") || broke 'read the sparse-checkout file'
  fact "$facts" "sparse_patterns_level_$1" "$patterns"
}

probe() {
  target=$1; shift
  capture "$target" tool "$@"
  storage_sample
  [ -s "$target" ] || broke "capture $target"
}

guidance() {
  stage=guidance
  wait_until 900 ready 0 || broke 'root not ready after 900 seconds'
  probe "$out/guidance/query.txt" cli "$deep" query parityLineage0 -j
  probe "$out/guidance/callers.txt" cli "$deep" callers parityLineage0 -j
  probe "$out/guidance/explore.txt" cli "$deep" explore parity-lineage/Level0.swift
  probe "$out/guidance/status.txt" cli "$deep" status -j
  probe "$out/guidance/prompt-hook.txt" cli "$deep" prompt-hook
  probe "$out/guidance/call-status.txt" call "$deep" status "{\"projectPath\":\"$deep\"}"
  probe "$out/guidance/call-search.txt" call "$deep" search "{\"query\":\"parityLineage0\",\"projectPath\":\"$deep\"}"
}

compare() {
  stage=expected
  head=$(git -C "$deep" rev-parse HEAD) || broke 'read HEAD'
  git clone -q --no-checkout "$clone" "$expected" || broke 'clone'
  if cone_expected; then sparse "$expected" || broke 'sparse checkout'; fi
  git -C "$expected" checkout -q --detach "$head" || broke 'checkout'
  time_stage expected_index tool index "$expected"
  if [ "$lineage_stop" = sparse-set ]; then
    [ "$layout" != sparse ] || sparse_set
    return
  fi
  storage_sample
  storage_step expected-view
  since=$(date +%s)
  if [ "$layout" != given ]; then
    edit
    untracked
    missed_watch
    [ "$layout" = plain ] || sparse_set
    commit_head
  fi
  [ "$layout" = plain ] || outside_cone
  fact "$facts" seconds_cases "$(( $(date +%s) - since ))"
}

size() {
  key=$1; shift
  find "$@" -type f -exec stat "$stat_flag" "$stat_fmt" {} + >"$run_dir/home/bytes" || broke "size $key"
  fact "$facts" "kb_$key" "$(awk '{n+=$1} END {print int((n+1023)/1024)}' "$run_dir/home/bytes")"
}

sizes() {
  stage=sizes
  if [ "$layout" = given ]; then
    size levels $given_levels
    size index $given_levels -path '*/.ccting/*'
  else
    size clone "$clone"
    size levels "$run_dir/levels"
    size index "$run_dir" -path '*/.ccting/*'
  fi
  if [ -d "$expected" ]; then size expected "$expected"; else fact "$facts" kb_expected 0; fi
  size state "$PARITY_STATE"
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
