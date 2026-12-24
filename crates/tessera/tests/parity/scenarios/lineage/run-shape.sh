#!/bin/sh
# run-shape.sh <moot|ting> <shape> <run-dir> <answers-dir>: 0 captured, 1 broken, 2 usage.
set -u
[ "$#" = 4 ] || exit 2
start=$(date +%s)
PARITY_DIR=$(cd "$(dirname "$0")/../.." && pwd)
SIDE=tessera
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/scenarios/lineage/cases.sh"
corpus=$1; shape=$2; run_dir=$3; out="$4/$1-$2"
facts="$out/facts.tsv"
clone="$run_dir/clone"; expected="$run_dir/expected"
case "$corpus" in
  moot) narrow=apps/mootx01/Sources/MootInstallerCore; wide=apps/mootx01/Sources/mootx01 ;;
  ting) narrow=crates/name-segments; wide=crates/fts-tokens ;;
  *) echo "unknown corpus: $corpus" >&2; exit 2 ;;
esac
set -f
row=$(awk -F '\t' -v shape="$shape" '!/^#/ && $1 == shape {print $2, $3}' "$PARITY_DIR/scenarios/lineage/shapes.tsv")
[ -n "$row" ] || { echo "unknown shape: $shape" >&2; exit 2; }
set -- $row
layout=$1; shift
label=$#; last=$((label - 1))
mkdir -p "$(dirname "$out")" && mkdir "$out" || exit 1
fact "$facts" corpus "$corpus"; fact "$facts" shape "$shape"; fact "$facts" layout "$layout"; fact "$facts" shape_levels "$label"

broke() {
  fact "$facts" broke "$stage: $1"
  echo "$stage: $1" >&2
  exit 1
}

time_stage() {
  stage=$1; shift
  since=$(date +%s)
  "$@" || broke "exit $?"
  fact "$facts" "seconds_$stage" "$(( $(date +%s) - since ))"
}

commit() {
  git -C "$1" -c user.name=parity -c user.email=parity@localhost -c commit.gpgsign=false commit -q -am "$2"
}

add_symbol() {
  file="parity-lineage/Level$2.swift"
  printf 'func parityLineage%s() -> Int { %s }\n' "$2" "$3" >"$1/$file" &&
    git -C "$1" add "$file" && commit "$1" "level $2"
}

make_clone() {
  if [ "$corpus" = moot ]; then
    clone_corpus "$clone" || return 1
  else
    clone_pinned "$PARITY_WORK/corpus-ting" "$TING_CORPUS_COMMIT" "$clone" || return 1
  fi
  git -C "$clone" checkout -q -b lineage-develop && mkdir "$clone/parity-lineage" && add_symbol "$clone" 0 0
}

sparse() {
  [ "$layout" = plain ] || git -C "$1" sparse-checkout set --cone "$narrow" parity-lineage
}

attach_level() {
  if [ -z "$attach" ]; then
    answer=$(tool cli "$1" project register "$1" --base "$2") || return 1
    case "$answer" in
      *'chain comes from version control'*) attach=vcs-parent ;;
      *) attach=register-base ;;
    esac
    fact "$facts" attach "$attach"
    [ "$attach" = vcs-parent ] || return 0
  fi
  case "$attach" in
    vcs-parent) git -C "$clone" config "branch.lineage-$3.ccvcslibParent" "lineage-$4" ;;
    *) tool cli "$1" project register "$1" --base "$2" ;;
  esac
}

ready() {
  tool cli "$deep" query "parityLineage$1" -j
  [ "$?" != 75 ]
}

make_levels() {
  parent=$clone; branch=$1; shift
  k=0
  for name do
    k=$((k + 1)); deep="$run_dir/levels/$k-$name"
    stage=level_$k
    git -C "$clone" worktree add -q -b "lineage-$name" "$deep" "lineage-$branch" || broke 'worktree add'
    sparse "$deep" || broke 'sparse checkout'
    add_symbol "$deep" "$k" "parityLineage$((k - 1))() + 1" || broke 'commit symbol'
    since=$(date +%s)
    attach_level "$deep" "$parent" "$name" "$branch" || broke 'attach'
    wait_until 900 ready "$k" || broke 'not ready after 900 seconds'
    fact "$facts" "seconds_$stage" "$(( $(date +%s) - since ))"
    parent=$deep; branch=$name
  done
  fact "$facts" seconds_first_answer "$(( $(date +%s) - start ))"
  fact "$facts" ting_root "$deep"; fact "$facts" expected_root "$expected"
}

probe() {
  target=$1; shift
  capture "$target" tool "$@"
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
  sparse "$expected" || broke 'sparse checkout'
  git -C "$expected" checkout -q --detach "$head" || broke 'checkout'
  time_stage expected_index tool index "$expected"
  since=$(date +%s)
  edit
  untracked
  missed_watch
  [ "$layout" = plain ] || sparse_set
  commit_head
  fact "$facts" seconds_cases "$(( $(date +%s) - since ))"
}

read_depth() {
  stage=depth
  tool cli "$deep" status -j >"$out/status-depth.json" || broke "status exit $?"
  if depth=$(node "$PARITY_DIR/bin/index_state_depth.mjs" "$out/status-depth.json"); then
    fact "$facts" depth_read index-state; fact "$facts" levels "$depth"
    [ "$depth" = "$label" ] || broke "depth $depth, shape says $label"
  elif [ "$label" -gt 8 ]; then
    depth=$label; fact "$facts" depth_read guidance
  else
    broke 'status -j has no indexState list'
  fi
}

size() {
  key=$1; shift
  find "$@" -type f -exec stat "$stat_flag" "$stat_fmt" {} + >"$run_dir/home/bytes" || broke "size $key"
  fact "$facts" "kb_$key" "$(awk '{n+=$1} END {print int((n+1023)/1024)}' "$run_dir/home/bytes")"
}

run() {
  stage=setup
  attach=
  side_env "$run_dir"
  require_tool
  own_run "$run_dir" clone levels expected
  make_side_dirs || broke 'side directories'
  export CCTING_WATCH=vcs
  fact "$facts" watch "$CCTING_WATCH"
  fact "$facts" branches "$(printf 'lineage-%s ' "$@")"
  version=$("$TESSERA_BIN" version) || broke 'version'
  fact "$facts" ting_version "$(printf '%s\n' "$version" | head -n 1)"
  if [ "$corpus" = ting ]; then
    stage=prepare_cache; since=$(date +%s)
    sh "$PARITY_DIR/bin/prepare-corpus.sh" ting || {
      rc=$?; [ "$rc" != 2 ] || exit 2; broke "exit $rc"; }
    fact "$facts" seconds_prepare_cache "$(( $(date +%s) - since ))"
  fi
  time_stage clone make_clone
  time_stage develop_index tool index "$clone"
  make_levels "$@"
  read_depth
  if [ "$depth" -gt 8 ]; then guidance; else compare; fi
  stage=sizes
  case $(uname) in Darwin) stat_flag=-f; stat_fmt=%z ;; *) stat_flag=-c; stat_fmt=%s ;; esac
  size clone "$clone"
  size levels "$run_dir/levels"
  if [ -d "$expected" ]; then size expected "$expected"; else fact "$facts" kb_expected 0; fi
  size index "$run_dir" -path '*/.ccting/*'
  size state "$PARITY_STATE"
  fact "$facts" seconds_total "$(( $(date +%s) - start ))"
}

(run "$@")
rc=$?
case "$rc" in 0|2) exit "$rc" ;; esac
stage=run
grep -q '^broke[[:space:]]' "$out/facts.tsv" || broke "setup or cleanup exit $rc"
exit 1
