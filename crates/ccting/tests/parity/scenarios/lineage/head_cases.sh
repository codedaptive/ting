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
