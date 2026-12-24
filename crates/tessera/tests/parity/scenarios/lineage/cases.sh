ask() {
  stage="$1/$2"
  fact "$facts" "edited $stage" "$5"
  tool sync "$expected" >/dev/null || broke 'expected sync'
  queries "$3" "$4" "$5"
  stage=$stage-fresh
  tool call "$deep" status "{\"projectPath\":\"$deep\",\"fresh\":true}" >/dev/null || broke 'fresh status'
  queries "$3" "$4" "$5"
}

queries() {
  for side in ting expected; do
    dir=$deep; [ "$side" = ting ] || dir=$expected
    probe "$out/$stage/query.$side.txt" cli "$dir" query "$1" -j
    probe "$out/$stage/callers-root.$side.txt" cli "$dir" callers parityLineage0 -j
    probe "$out/$stage/callers-callee.$side.txt" cli "$dir" callers "$2" -j
    probe "$out/$stage/explore.$side.txt" cli "$dir" explore "$3"
  done
}

edit() {
  stage=edit; file=parity-lineage/Level0.swift
  for dir in "$deep" "$expected"; do
    echo 'func parityLineageEdit() -> Int { parityLineage1() }' >>"$dir/$file" || broke 'append'
  done
  ask edit edited parityLineageEdit parityLineage1 "$file"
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
  for dir in "$deep" "$expected"; do git -C "$dir" sparse-checkout add "$wide" || broke 'widen'; done
  git -C "$deep" ls-files -- "$wide" >"$PARITY_HOME/tracked" || broke 'ls-files'
  while IFS= read -r file; do
    case "$file" in *.rs|*.swift) ;; *) continue ;; esac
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
    commit "$dir" commit || broke 'commit'
  done
  ask commit-head committed parityLineageCommit "parityLineage$last" "$file"
}
