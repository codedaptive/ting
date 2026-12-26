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
