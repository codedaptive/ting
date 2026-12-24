rss_start() {
  [ -n "${PARITY_RSS:-}" ] || return 0
  rss_stop_file="$PARITY_HOME/rss-level-$1.stop"
  mkdir -p "$out/rss" || broke 'rss folder'
  node "$PARITY_DIR/tool/rss_until_stopped.mjs" --match "$TESSERA_BIN" --driver-pid "$$" --interval-ms 500 \
    --stop "$rss_stop_file" --out "$out/rss/level-$1.json" \
    >"$PARITY_HOME/rss-level-$1.peak" 2>"$PARITY_HOME/rss-level-$1.err" &
  rss_pid=$!
}

rss_stop() {
  [ -n "${PARITY_RSS:-}" ] || return 0
  : >"$rss_stop_file" || broke 'rss stop file'
  wait "$rss_pid" || broke "rss sampler exit $?: $(head -n 1 "$PARITY_HOME/rss-level-$1.err")"
  fact "$facts" "rss_peak_kb_level_$1" "$(cat "$PARITY_HOME/rss-level-$1.peak")"
}
