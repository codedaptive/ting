first_index() {
  storage_sample
  rss_start 1
  time_stage develop_index tool index "$1"
  storage_sample
  read_depth 1 "$1"
  [ "$label" -eq 1 ] || rss_stop 1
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
    [ "$((k + 1))" -eq "$label" ] || rss_stop "$((k + 1))"
    parent=$deep; branch=$name
  done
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
