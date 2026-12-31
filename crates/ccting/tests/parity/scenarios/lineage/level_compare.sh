compare_levels() {
  mkdir -p "$run_dir/views" || broke 'views folder'
  lv_n=1; lv_last=$last
  [ "$layout" != given ] || lv_last=$label
  while [ "$lv_n" -le "$lv_last" ]; do
    compare_level "$lv_n"
    lv_n=$((lv_n + 1))
  done
}

compare_level() {
  stage="level-$1/view"
  lv_since=$(date +%s)
  lv_symbol=$(($1 - 1)); lv_callee=$((lv_symbol > 0 ? lv_symbol - 1 : 0))
  lv_view="$run_dir/views/level-$1"
  level_root "$1"
  lv_head=$(git -C "$lv_root" rev-parse HEAD) || broke 'read HEAD'
  make_view "$1"
  fact "$facts" "ting_root_level_$1" "$lv_root"
  fact "$facts" "expected_root_level_$1" "$lv_view"
  fact "$facts" "head_level_$1" "$(git -C "$lv_view" rev-parse HEAD)"
  lv_scope=$(git -C "$lv_view" sparse-checkout list 2>/dev/null | paste -s -d ' ' -)
  fact "$facts" "scope_level_$1" "${lv_scope:-full}"
  case "$layout-$1-$lv_scope" in
    given-1-) fact "$facts" sparse_reference full ;;
    given-1-*) fact "$facts" sparse_reference level-1-cone ;;
  esac
  time_stage "expected_index_level_$1" tool index "$lv_view"
  stage="level-$1/head-fresh"
  capture "$out/level-$1/fresh-status.txt" tool call "$lv_root" status "{\"projectPath\":\"$lv_root\",\"fresh\":true}" ||
    fact "$facts" "head_status_level_$1" "exit $?, answer in level-$1/fresh-status.txt"
  queries "$lv_root" "$lv_view" "parityLineage$lv_symbol" "parityLineage$lv_callee" "parity-lineage/Level$lv_symbol.swift"
  storage_step "compare-level-$1"
  size "view_level_$1" "$lv_view"
  fact "$facts" "seconds_compare_level_$1" "$(( $(date +%s) - lv_since ))"
  rm -rf "$lv_view" || broke 'remove view'
}

level_root() {
  if [ -n "${fresh_root:-}" ] && [ "$1" -gt "$label" ]; then
    lv_root=$fresh_root
    return
  fi
  if [ "$layout" = given ]; then
    lv_root=$(given_folder "$1")
    return
  fi
  lv_root=$clone
  [ "$1" -gt 1 ] || return 0
  set +f
  set -- "$run_dir/levels/$(($1 - 1))-"*
  set -f
  [ "$#" = 1 ] && [ -d "$1" ] || broke 'find the level folder'
  lv_root=$1
}

make_view() {
  git clone -q --no-checkout "$clone" "$lv_view" || broke 'clone'
  if { cone_expected || [ "$layout-$1" = given-1 ]; } &&
    lv_scope=$(git -C "$lv_root" sparse-checkout list 2>/dev/null) && [ -n "$lv_scope" ]; then
    printf '%s\n' "$lv_scope" | git -C "$lv_view" sparse-checkout set --cone --stdin || broke 'sparse checkout'
  fi
  git -C "$lv_view" checkout -q --detach "$lv_head" || broke 'checkout'
}
