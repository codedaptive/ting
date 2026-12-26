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
    narrow=$LARGE_NARROW; wide=$LARGE_WIDE
    [ -n "$narrow" ] || { echo "run-shape: LARGE_NARROW is empty" >&2; exit 2; }
    [ -n "$wide" ] || { echo "run-shape: LARGE_WIDE is empty" >&2; exit 2; } ;;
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

ready() {
  storage_sample
  mkdir -p "$out/depth" || broke 'depth folder'
  capture "$out/depth/ready-level-$1.txt" tool cli "$deep" query "parityLineage$1" -j
  rc=$?
  hit=
  if [ "$rc" = 0 ]; then
    node "$PARITY_DIR/bin/query_hit.mjs" "$out/depth/ready-level-$1.txt" "parityLineage$1"
    case "$?" in
      0) hit=yes ;;
      1) ;;
      *) broke "query answer not JSON, answer in depth/ready-level-$1.txt" ;;
    esac
  fi
  [ -z "$record" ] || first_call "$1" "$rc" "$hit"
  case "$rc" in
    0) [ -z "$hit" ] || return 0; return 1 ;;
    75) return 1 ;;
    1) [ -z "$ninth" ] || return 0 ;;
  esac
  broke "query exit $rc, answer in depth/ready-level-$1.txt"
}

first_call() {
  if [ -z "$first_seen" ]; then
    first_seen=yes; first_ready=$3; first_exit=$2
    [ "$2" != 0 ] || [ -n "$3" ] || first_exit="0 without parityLineage$1"
    mkdir -p "$out/first-call" && cp "$out/depth/ready-level-$1.txt" "$out/first-call/level-$1.txt" &&
      fact "$facts" "first_call_exit_$1" "$first_exit" || broke "write first-call/level-$1.txt"
  fi
  [ "$2" = 75 ] && [ -z "$status_seen" ] || return 0
  status_seen=yes
  building="$out/first-call/level-$1-status-building.json"
  : >"$building" || broke "write $building"
  tool cli "$deep" status -j >"$building" 2>/dev/null
  fact "$facts" "status_building_$1" "taken exit $?" || broke "write status_building_$1"
}

ready_record() {
  cp "$out/depth/ready-level-$1.txt" "$out/first-call/level-$1-ready.txt" &&
    fact "$facts" "ready_exit_$1" 0 || broke "write first-call/level-$1-ready.txt"
  if [ -n "$first_ready" ]; then untaken='not taken: ready at first call'
  else untaken='not taken: no building answer before ready'; fi
  [ -n "$status_seen" ] || fact "$facts" "status_building_$1" "$untaken" || broke "write status_building_$1"
  job_lines="$out/first-call/level-$1-builder.txt"
  if [ -f "$PARITY_STATE/builder.log" ]; then
    awk -v root="$deep" '$2 == "job" && $3 == "start" && $5 == root' "$PARITY_STATE/builder.log" >"$job_lines"
  else
    : >"$job_lines"
  fi || broke "write $job_lines"
  fact "$facts" "builder_line_$1" "$(head -n 1 "$job_lines")" || broke "write builder_line_$1"
}

level_ready() {
  ninth=; bound=${PARITY_LINEAGE_READY_S:-900}
  first_seen=; first_ready=; status_seen=; record=yes
  [ "$(($1 + 1))" -le 8 ] || { record=; ninth=yes; ninth_listing "$out/ninth/before.tsv"; }
  wait_until "$bound" ready "$1" || {
    fact "$facts" not_ready "level_$1 $(( $(date +%s) - since ))"
    broke "not ready after $bound seconds"
  }
  fact "$facts" "seconds_$stage" "$(( $(date +%s) - since ))"
  [ -z "$record" ] || ready_record "$1"
  [ "$(($1 + 1))" -gt 8 ] || read_depth "$(($1 + 1))" "$deep"
  rss_stop "$(($1 + 1))"
  storage_step "checkout-$(($1 + 1))"
}

first_index() {
  storage_sample
  rss_start 1
  time_stage develop_index tool index "$1"
  storage_sample
  read_depth 1 "$1"
  rss_stop 1
  storage_step first-checkout
}

make_levels() {
  parent=$clone; branch=$1; shift
  k=0
  git -C "$clone" config ccvcslib.trunk "lineage-$branch" || broke 'set trunk'
  fact "$facts" trunk "$(git -C "$clone" config --get ccvcslib.trunk)"
  fact "$facts" commit_level_1 "$(git -C "$clone" rev-parse HEAD)"
  for name do
    k=$((k + 1)); deep="$run_dir/levels/$k-$name"
    stage=level_$k
    git -C "$clone" worktree add -q -b "lineage-$name" "$deep" "lineage-$branch" || broke 'worktree add'
    sparse "$deep" || broke 'sparse checkout'
    [ "$layout" = plain ] || sparse_facts "$((k + 1))"
    add_symbol "$deep" "$k" "parityLineage$((k - 1))() + 1" || broke 'commit symbol'
    fact "$facts" "commit_level_$((k + 1))" "$(git -C "$deep" rev-parse HEAD)"
    rss_start "$((k + 1))"
    since=$(date +%s)
    git -C "$clone" config "branch.lineage-$name.ccvcslibParent" "lineage-$branch" || broke 'set parent'
    fact "$facts" "parent_level_$((k + 1))" "$(git -C "$clone" config --get "branch.lineage-$name.ccvcslibParent")"
    level_ready "$k"
    [ "$label" -lt 4 ] || [ "$((k + 1))" -ne "$(( label > 8 ? 8 : label ))" ] || parent_moves "$deep" "$parent" "lineage-$branch"
    parent=$deep; branch=$name
  done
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

read_depth() {
  stage=depth_level_$1
  mkdir -p "$out/depth" || broke 'depth folder'
  depth_tries=0; depth_late=0
  wait_until "${PARITY_LINEAGE_READY_S:-900}" depth_status "$1" "$2"
  [ "$depth_rc" = 0 ] || broke "status exit $depth_rc"
  [ "$depth_late" = 0 ] || fact "$facts" "not_read_in_time_level_$1" "$depth_late"
  ! depth_unread "$1" || broke "indexState not read: notReadInTime $depth_late times in $depth_tries tries"
  depth=$(node "$PARITY_DIR/bin/index_state_depth.mjs" "$out/depth/level-$1.json" "$2" 2>&1) || case "$depth" in
    *' has no indexState list') broke 'status -j has no indexState list' ;;
    *) broke "${depth#index_state_depth: }" ;;
  esac
  fact "$facts" "depth_level_$1" "$depth"
}

depth_unread() {
  grep -q '"notReadInTime":\[[^]]*"indexState"' "$out/depth/level-$1.json"
}

depth_status() {
  depth_tries=$((depth_tries + 1))
  tool cli "$2" status -j >"$out/depth/level-$1.json"
  depth_rc=$?
  [ "$depth_rc" = 0 ] && depth_unread "$1" || return 0
  depth_late=$((depth_late + 1))
  cp "$out/depth/level-$1.json" "$out/depth/level-$1-not-read-$depth_late.json" || return 0
  [ "$depth_tries" -ge "${PARITY_LINEAGE_DEPTH_TRIES:-20}" ]
}

ninth_listing() {
  listing=$1
  mkdir -p "$out/ninth" && : >"$listing" || broke "write $listing"
  set +f
  set -- "$PARITY_STATE" "$clone/.ccting" "$run_dir"/levels/*
  set -f
  for folder do
    case "$folder" in
      "$PARITY_STATE") area=state ;;
      "$clone/.ccting") area=clone/.ccting ;;
      *) area="levels/${folder##*/}/.ccting"; folder="$folder/.ccting" ;;
    esac
    rows=$(state_listing "$folder") || broke "list $folder"
    [ -z "$rows" ] || printf '%s\n' "$rows" | awk -v area="$area/" '{ print area $0 }' >>"$listing" ||
      broke "write $listing"
  done
}

ninth_after() {
  stage=ninth
  ninth_listing "$out/ninth/after.tsv"
  if [ -f "$PARITY_STATE/builder.log" ]; then
    cp "$PARITY_STATE/builder.log" "$out/ninth/builder.log"
  else
    : >"$out/ninth/builder.log"
  fi || broke 'copy builder.log'
}

size() {
  key=$1; shift
  find "$@" -type f -exec stat "$stat_flag" "$stat_fmt" {} + >"$run_dir/home/bytes" || broke "size $key"
  fact "$facts" "kb_$key" "$(awk '{n+=$1} END {print int((n+1023)/1024)}' "$run_dir/home/bytes")"
}

git_levels() {
  stage=prepare_cache; since=$(date +%s)
  sh "$PARITY_DIR/bin/prepare-corpus.sh" "$corpus" || {
    rc=$?; [ "$rc" != 2 ] || exit 2; broke "exit $rc"; }
  fact "$facts" seconds_prepare_cache "$(( $(date +%s) - since ))"
  time_stage clone make_clone
  first_index "$clone"
  make_levels "$@"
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
    [ "$lineage_stop" = sparse-set ] || compare_levels
    [ "$lineage_stop" = levels ] || compare
  fi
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
