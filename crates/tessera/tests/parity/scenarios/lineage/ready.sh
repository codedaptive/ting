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
    deep_real=$(cd "$deep" && pwd -P) &&
      awk -v root="$deep" -v real="$deep_real" '$2 == "job" && $3 == "start" && ($5 == root || $5 == real)' \
        "$PARITY_STATE/builder.log" >"$job_lines"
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
  storage_step "checkout-$(($1 + 1))"
}
