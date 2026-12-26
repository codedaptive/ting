rss_pid=

rss_start() {
  [ -n "${PARITY_RSS:-}" ] || return 0
  rss_level=$1
  rss_stop_file="$PARITY_HOME/rss-level-$rss_level.stop"
  mkdir -p "$out/rss" || broke 'rss folder'
  case $(uname) in
    Darwin) rss_match=state-dir; set -- --state-dir "$PARITY_STATE" ;;
    *) rss_match=binary; set -- ;;
  esac
  [ "$rss_level" != 1 ] || fact "$facts" rss_match "$rss_match"
  node "$PARITY_DIR/tool/rss_sample.mjs" --match "$TESSERA_BIN" "$@" --driver-pid "$$" --interval-ms 500 \
    --stop "$rss_stop_file" --out "$out/rss/level-$rss_level.json" \
    >"$PARITY_HOME/rss-level-$rss_level.peak" 2>"$PARITY_HOME/rss-level-$rss_level.err" &
  rss_pid=$!
}

rss_end() {
  rss_ending=$rss_pid; rss_pid=
  touch "$rss_stop_file" || kill "$rss_ending"
  wait "$rss_ending"
}

rss_stop() {
  [ -n "$rss_pid" ] || return 0
  rss_end || broke "rss sampler exit $?: $(head -n 1 "$PARITY_HOME/rss-level-$1.err")"
  fact "$facts" "rss_peak_kb_level_$1" "$(cat "$PARITY_HOME/rss-level-$1.peak")"
}

rss_abandon() {
  [ -z "$rss_pid" ] || rss_end
}
