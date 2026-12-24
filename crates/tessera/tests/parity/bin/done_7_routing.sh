# shellcheck shell=sh
index_hashes() {
  : >"$2"
  [ -d "$1/.ccting" ] || return 0
  find "$1/.ccting" -type f -name '*.db' | LC_ALL=C sort | while IFS= read -r _ih_db; do
    shasum -a 256 "$_ih_db"
  done >"$2"
}

_hr_ready_pid() {
  _hr_pid=$(sed -n 's/^{"op":"ready","pid":\([0-9][0-9]*\)}$/\1/p' "$_hr_prefix.out" | head -n 1)
  [ -n "$_hr_pid" ]
}

_hr_sampled() {
  if _hr_ready_pid; then
    cp "$_hr_state/builder.pid" "$_hr_prefix.lock.part" &&
      grep -qF -e "\"pid\":$_hr_pid," -e "\"pid\":$_hr_pid}" "$_hr_prefix.lock.part" &&
      mv "$_hr_prefix.lock.part" "$_hr_prefix.lock" && return 0
  fi
  ! kill -0 "$_hr_job"
}

held_run() {
  _hr_state=$1 _hr_fifo=$2 _hr_prefix=$3
  shift 3
  mkfifo "$_hr_fifo" || return 1
  "$@" <"$_hr_fifo" >"$_hr_prefix.out" 2>"$_hr_prefix.err" &
  _hr_job=$!
  exec 9>"$_hr_fifo"
  wait_until 60 _hr_sampled
  exec 9>&-
  wait "$_hr_job"
  echo "$?" >"$_hr_prefix.code"
  rm -f "$_hr_fifo" "$_hr_prefix.lock.part"
}

run_row() {
  _rr_state=$1 _rr_fifo=$2 _rr_prefix=$3 _rr_in=$4 _rr_root=$5 _rr_word=$6
  shift 6
  case "$_rr_word" in builder | worker) index_hashes "$_rr_root" "$_rr_prefix.before" ;; esac
  case "$_rr_word" in
    builder) held_run "$_rr_state" "$_rr_fifo" "$_rr_prefix" "$@" ;;
    *)
      "$@" <"$_rr_in" >"$_rr_prefix.out" 2>"$_rr_prefix.err"
      echo "$?" >"$_rr_prefix.code" ;;
  esac
  case "$_rr_word" in builder | worker) index_hashes "$_rr_root" "$_rr_prefix.after" ;; esac
}
