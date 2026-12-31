fresh_cut=

fresh_worktree() {
  fresh_level=$((label + 1))
  if [ "$label" -ge 8 ]; then
    fact "$facts" fresh_worktree "not run: level $fresh_level is past the depth ceiling of 8"
    return
  fi
  stage=fresh_worktree
  fresh_root="$run_dir/levels/$label-fresh"
  fresh_out="$out/fresh-worktree"
  fresh_parent=$(git -C "$deep" symbolic-ref --short HEAD) || broke 'read parent branch'
  git -C "$clone" worktree add -q -b lineage-fresh "$fresh_root" "$fresh_parent" || broke 'worktree add'
  fresh_cut=yes
  fresh_compare
  stage=fresh_worktree
  git -C "$clone" worktree remove --force "$fresh_root" || broke 'remove fresh worktree'
  git -C "$clone" config --unset branch.lineage-fresh.ccvcslibParent || broke 'unset fresh parent'
  git -C "$clone" branch -q -D lineage-fresh || broke 'remove fresh branch'
  fresh_cut=
  fact "$facts" fresh_removed yes
}

fresh_abandon() {
  [ -n "$fresh_cut" ] || return 0
  fresh_cut=
  git -C "$clone" worktree remove --force "$fresh_root" 2>/dev/null || [ ! -e "$fresh_root" ] ||
    echo "fresh worktree not removed: $fresh_root" >&2
  ! git -C "$clone" config --get branch.lineage-fresh.ccvcslibParent >/dev/null ||
    git -C "$clone" config --unset branch.lineage-fresh.ccvcslibParent || :
  ! git -C "$clone" show-ref -q --verify refs/heads/lineage-fresh ||
    git -C "$clone" branch -q -D lineage-fresh || :
}

fresh_compare() {
  sparse "$fresh_root" || broke 'sparse checkout'
  add_symbol "$fresh_root" "$label" "parityLineage$last() + 1" || broke 'commit symbol'
  git -C "$clone" config branch.lineage-fresh.ccvcslibParent "$fresh_parent" || broke 'set parent'
  fresh_commit=$(git -C "$fresh_root" rev-parse HEAD) || broke 'read fresh HEAD'
  fact "$facts" fresh_worktree cut
  fact "$facts" fresh_root "$fresh_root"
  fresh_common=$(given_common_dir "$fresh_root") || broke 'find the git common dir'
  fact "$facts" fresh_common_dir "$fresh_common"
  fact "$facts" fresh_parent "$fresh_parent"
  fact "$facts" fresh_commit "$fresh_commit"
  fresh_wait
  compare_level "$fresh_level"
}

fresh_wait() {
  fresh_mark=$(log_mark) || broke 'read builder.log'
  fresh_first=yes; fresh_status_seen=no; fresh_fail=
  fresh_bound=${PARITY_LINEAGE_READY_S:-900}
  since=$(date +%s)
  wait_until "$fresh_bound" fresh_ready || {
    fact "$facts" not_ready "fresh $(( $(date +%s) - since ))"
    broke "not ready after $fresh_bound seconds"
  }
  if [ -n "$fresh_fail" ]; then
    fact "$facts" fresh_ready_exit "$fresh_fail"
    [ "$fresh_status_seen" = yes ] || fact "$facts" fresh_status "not taken: query exit $fresh_fail"
  else
    fact "$facts" seconds_fresh_ready "$(( $(date +%s) - since ))"
    cp "$fresh_out/probe.txt" "$fresh_out/ready.txt" || broke 'write fresh-worktree/ready.txt'
    fact "$facts" fresh_ready_exit 0
    [ "$fresh_status_seen" = yes ] || fact "$facts" fresh_status 'not taken: no queued answer before ready'
  fi
  fresh_jobs
}

fresh_ready() {
  capture "$fresh_out/probe.txt" tool cli "$fresh_root" query "parityLineage$label" -j
  fresh_exit=$?
  if [ "$fresh_exit" = 0 ]; then
    node "$PARITY_DIR/bin/query_hit.mjs" "$fresh_out/probe.txt" "parityLineage$label"
    case "$?" in
      0) ;;
      1) fresh_exit="0 without parityLineage$label" ;;
      *) fresh_exit='0 not JSON'; fresh_fail=$fresh_exit ;;
    esac
  elif [ "$fresh_exit" != 75 ]; then
    fresh_fail=$fresh_exit
  fi
  [ "$fresh_first" = no ] || fresh_first_call
  [ -z "$fresh_fail" ] || return 0
  if [ "$fresh_exit" = 75 ] && [ "$fresh_status_seen" = no ]; then
    fresh_status_seen=yes
    tool cli "$fresh_root" status -j >"$fresh_out/status-queued.json"
    fact "$facts" fresh_status "taken exit $?"
  fi
  [ "$fresh_exit" = 0 ]
}

fresh_first_call() {
  fresh_first=no
  cp "$fresh_out/probe.txt" "$fresh_out/first-call.txt" || broke 'write fresh-worktree/first-call.txt'
  fact "$facts" fresh_first_call_exit "$fresh_exit"
  fresh_note=$(awk '
    /^--- / { exit }
    { answer = answer $0 }
    END {
      if (answer ~ /"indexBuild"[[:space:]]*:[[:space:]]*"queued"/) print "queued"
      else if (answer ~ /"indexBuild"[[:space:]]*:[[:space:]]*"building"/) print "building"
      else print "none"
    }' "$fresh_out/first-call.txt") || broke 'read fresh first call'
  fact "$facts" fresh_first_call_note "$fresh_note"
}

fresh_jobs() {
  log_since "$fresh_mark" >"$fresh_out/builder.log" || broke 'copy builder.log'
  while IFS= read -r fresh_line; do
    case "$fresh_line" in
      *' job start '*) fact "$facts" fresh_job "$fresh_line" ;;
    esac
  done <"$fresh_out/builder.log"
}
