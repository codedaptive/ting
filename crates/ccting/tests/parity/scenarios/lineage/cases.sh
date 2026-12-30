ask() {
  stage="$1/$2"
  fact "$facts" "edited $stage" "$5"
  tool sync "$expected" >/dev/null || broke 'expected sync'
  capture "$out/$stage/at-once-status.txt" tool cli "$deep" status -j || :
  fact "$facts" "at-once $stage" "$(tr -d ' \n' <"$out/$stage/at-once-status.txt" | grep -o '"pendingChanges":{[^}]*}' || :)"
  queries "$deep" "$expected" "$3" "$4" "$5"
  stage=$stage-fresh
  tool call "$deep" status "{\"projectPath\":\"$deep\",\"fresh\":true}" >/dev/null || broke 'fresh status'
  queries "$deep" "$expected" "$3" "$4" "$5"
}

queries() {
  for side in ting expected; do
    dir=$1; [ "$side" = ting ] || dir=$2
    probe "$out/$stage/query.$side.txt" cli "$dir" query "$3" -j
    probe "$out/$stage/callers-root.$side.txt" cli "$dir" callers parityLineage0 -j
    probe "$out/$stage/callers-callee.$side.txt" cli "$dir" callers "$4" -j
    probe "$out/$stage/explore.$side.txt" cli "$dir" explore "$5"
    probe "$out/$stage/node.$side.txt" cli "$dir" node "$3"
    probe "$out/$stage/callees.$side.txt" cli "$dir" callees "$3" -j
    probe "$out/$stage/impact.$side.txt" cli "$dir" impact "$4" -j
    probe "$out/$stage/files.$side.txt" cli "$dir" files -j
    probe "$out/$stage/status.$side.txt" cli "$dir" status -j
  done
}

edit() {
  stage=edit; file=parity-lineage/Level0.swift
  for dir in "$deep" "$expected"; do
    echo 'func parityLineageEdit() -> Int { parityLineage1() }' >>"$dir/$file" || broke 'append'
  done
  ask edit edited parityLineageEdit parityLineage1 "$file"
  storage_step edit
  for dir in "$deep" "$expected"; do git -C "$dir" checkout -- "$file" || broke 'revert'; done
  ask edit reverted parityLineageEdit parityLineage1 "$file"
}

untracked() {
  stage=untracked; file=parity-lineage/Untracked.swift
  for dir in "$deep" "$expected"; do
    echo 'func parityLineageUntracked() -> Int { parityLineage0() }' >"$dir/$file" || broke 'write'
  done
  ask untracked added parityLineageUntracked parityLineage0 "$file"
  rm "$deep/$file" "$expected/$file"
  [ "$?" = 0 ] || broke 'remove'
  ask untracked removed parityLineageUntracked parityLineage0 "$file"
}

missed_watch() {
  stage=missed-watch; file=parity-lineage/Level1.swift
  tool stop || broke 'stop'
  for dir in "$deep" "$expected"; do
    echo 'func parityLineageMissed() -> Int { parityLineage0() }' >>"$dir/$file" || broke 'append'
  done
  ask missed-watch after-restart parityLineageMissed parityLineage0 "$file"
}

sparse_set() {
  stage=sparse-set
  set -- "$deep"
  if cone_expected; then set -- "$@" "$expected"; fi
  for dir do git -C "$dir" sparse-checkout add "$wide" || broke 'widen'; done
  git -C "$deep" ls-files -- "$wide" >"$PARITY_HOME/tracked" || broke 'ls-files'
  while IFS= read -r file; do
    case "$file" in "$narrow"/*) continue ;; *.rs|*.swift) ;; *) continue ;; esac
    sym=$(awk 'match($0, /(func|fn) [A-Za-z_][A-Za-z0-9_]*/) {
      s=substr($0,RSTART,RLENGTH); sub(/^(func|fn) /,"",s); print s; exit
    }' "$deep/$file")
    [ -n "$sym" ] || continue
    ask sparse-set widened "$sym" "$sym" "$file"
    return
  done <"$PARITY_HOME/tracked"
  broke "no function under $wide"
}

commit_head() {
  stage=commit-head; file="parity-lineage/Level$last.swift"
  for dir in "$deep" "$expected"; do
    echo "func parityLineageCommit() -> Int { parityLineage$last() }" >>"$dir/$file" || broke 'append'
    git -C "$dir" add "$file" && commit "$dir" commit || broke 'commit'
  done
  ask commit-head committed parityLineageCommit "parityLineage$last" "$file"
}

commit_without_checkout() {
  blob=$(echo "$outside_content" | git -C "$1" hash-object -w --stdin) &&
    git -C "$1" update-index --add --cacheinfo "100644,$blob,$file" &&
    git -C "$1" update-index --skip-worktree "$file" &&
    commit "$1" 'outside cone' || broke 'commit outside the cone'
  [ ! -e "$1/$file" ] || broke 'outside file checked out'
}

outside_cone() {
  stage=outside-cone; file=parity-outside/Outside.swift
  outside_content='func parityLineageOutside() -> Int { parityLineage0() }'
  commit_without_checkout "$deep"
  if cone_expected; then
    commit_without_checkout "$expected"
  else
    mkdir -p "$expected/${file%/*}" && echo "$outside_content" >"$expected/$file" &&
      git -C "$expected" add "$file" && commit "$expected" 'outside cone' || broke 'commit outside the cone'
  fi
  outside_tree=$(git -C "$deep" ls-tree HEAD -- "$file") && [ -n "$outside_tree" ] || broke 'outside file not committed'
  fact "$facts" outside_cone_file "$file"
  fact "$facts" outside_cone_tree "$outside_tree"
  ask outside-cone committed parityLineageOutside parityLineage0 "$file"
}

wait_for_moved_job() {
  moved_start=$(log_epoch "$job_start_time") || broke 'read prepare-graph start time'
  fact "$facts" parent_moves_queue "$((moved_start - moved_mark_epoch)) seconds"
  moved_bound=${PARITY_LINEAGE_MOVE_S:-1200}
  until moved_end=$(job_since prepare-graph "$moved_root" "$moved_mark"); do
    if [ "$(date -u +%s)" -gt "$((moved_start + moved_bound))" ]; then
      [ "$moved_recorded" = no ] || fact "$facts" parent_moves_wait "not run in time: no prepare-graph job end for $moved_root within $moved_bound seconds"
      return
    fi
    sleep 0.2
  done
  moved_finish=$(log_epoch "${moved_end%% *}") || broke 'read prepare-graph end time'
  moved_run=$((moved_finish - moved_start))
  if [ "$moved_run" -le "$moved_bound" ]; then
    fact "$facts" parent_moves_wait "waited $moved_run seconds"
  elif [ "$moved_recorded" != no ]; then
    fact "$facts" parent_moves_wait "not run in time: prepare-graph job on $moved_root ran $moved_run seconds, over the $moved_bound seconds deadline"
  fi
}

parent_moves() {
  stage=parent-moves; moved_dir="$out/parent-moves"; moved_file=parity-lineage/ParentMoves.swift
  mkdir -p "$moved_dir" || broke 'parent-moves folder'
  capture "$moved_dir/pins-before.txt" tool cli "$1" status -j || broke 'status before'
  moved_mark=$(log_mark) || broke 'read builder.log'
  moved_mark_epoch=$(date -u +%s)
  moved_root=$(given_common_dir "$2") || broke 'find the git common dir'
  echo 'func parityLineageParentMoved() -> Int { 0 }' >"$2/$moved_file" &&
    git -C "$2" add "$moved_file" && commit "$2" 'parent moves' || broke 'commit'
  moved_commit=$(git -C "$2" rev-parse HEAD) || broke 'read commit'
  fact "$facts" parent_moves_child "$1"; fact "$facts" parent_moves_parent "$2"
  fact "$facts" parent_moves_branch "$3"; fact "$facts" parent_moves_commit "$moved_commit"
  fact "$facts" parent_moves_root "$moved_root"
  fact "$facts" parent_moves_symbol parityLineageParentMoved
  moved_recorded=$(node "$PARITY_DIR/bin/recorded_branch.mjs" "$moved_dir/pins-before.txt" "$3") ||
    broke 'status before is not JSON, answer in parent-moves/pins-before.txt'
  fact "$facts" parent_moves_recorded "$moved_recorded"
  moved_start_bound=${PARITY_LINEAGE_START_S:-1200}
  if wait_until "$moved_start_bound" job_start_since prepare-graph "$moved_root" "$moved_mark"; then
    wait_for_moved_job
  elif [ "$moved_recorded" != no ]; then
    fact "$facts" parent_moves_wait "not run in time: no prepare-graph job start for $moved_root within $moved_start_bound seconds"
  fi
  capture "$moved_dir/answer-first.txt" tool cli "$1" query parityLineageParentMoved -j
  capture "$moved_dir/pins-after.txt" tool cli "$1" status -j || broke 'status after'
  capture "$moved_dir/answer.txt" tool cli "$1" query parityLineageParentMoved -j
  log_since "$moved_mark" >"$moved_dir/builder.log" || broke 'copy builder.log'
  moved_end=$(job_end_after_start prepare-graph "$moved_root" <"$moved_dir/builder.log") || moved_end=none
  fact "$facts" parent_moves_end "$moved_end"
}
