# Shared by bin/*.sh and scenarios/*.sh (sourced, never run). Needs PARITY_DIR, the crates/tessera/tests/parity folder.
# shellcheck shell=sh
. "$PARITY_DIR/harness.conf"
. "$PARITY_DIR/bin/own_run.sh"
# The scenarios' step helpers (answer, answer_exit, verdict, index_or_stop).
. "$PARITY_DIR/bin/scenario_steps.sh"
# Ting's off switch for its tokens-saved line (ccting_config).
. "$PARITY_DIR/bin/ccting_config.sh"

# The adapter, for the side this run uses ($SIDE: fork or tessera).
tool() { sh "$PARITY_DIR/tool/tool.sh" "$SIDE" "$@"; }

# require_tool: exits with the adapter's code (3: not built) when this side's tool cannot run. Call it after
# side_env and before making anything.
require_tool() { tool version >/dev/null || exit $?; }

# capture <answer-file> <command...>: runs the command and writes one answer file: its stdout, then its stderr
# under a "--- stderr ---" line when there is any, then "--- exit <code> ---". Returns the command's exit code.
# The command reads /dev/null: a caller looping over a pipe keeps its own input.
capture() {
  _f=$1; shift
  mkdir -p "$(dirname "$_f")"
  "$@" </dev/null >"$_f.out" 2>"$_f.err"
  _rc=$?
  { cat "$_f.out"
    if [ -s "$_f.err" ]; then echo "--- stderr ---"; cat "$_f.err"; fi
    echo "--- exit $_rc ---"; } >"$_f"
  rm -f "$_f.out" "$_f.err"
  return $_rc
}

fact() { printf '%s\t%s\n' "$2" "$3" >>"$1"; }

clone_pinned() {
  mkdir "$3" && git clone --quiet --no-checkout ${4:+"$4"} "$1" "$3" &&
    git -C "$3" checkout --quiet --detach "$2"
}

clone_corpus() { clone_pinned "$PARITY_WORK/corpus" "$CORPUS_COMMIT" "$1"; }

wait_until() {
  _end=$(( $(date +%s) + $1 )); shift
  until "$@" >/dev/null 2>&1; do
    sleep 0.2
    [ "$(date +%s)" -le "$_end" ] || return 1
  done
}

builder_log() {
  for _log in "$PARITY_STATE/builder.log.1" "$PARITY_STATE/builder.log"; do
    [ ! -f "$_log" ] || cat "$_log" || return 1
  done
}

log_mark() {
  _log="$PARITY_STATE/builder.log"
  _count=0; _first=
  [ ! -f "$_log" ] || _count=$(awk 'END { print NR }' "$_log") || return 1
  [ ! -f "$_log.1" ] || _first=$(head -n 1 "$_log.1") || return 1
  printf '%s %s\n' "$_count" "$_first"
}

log_since() {
  _log="$PARITY_STATE/builder.log"
  _count=${1%% *}; _first=${1#* }
  if [ -f "$_log.1" ] && [ "$(head -n 1 "$_log.1")" != "$_first" ]; then
    tail -n "+$((_count + 1))" "$_log.1" || return 1
    _count=0
  fi
  [ ! -f "$_log" ] || tail -n "+$((_count + 1))" "$_log"
}

job_pick() {
  awk -v e="$1" -v k="$2" -v r="$3" -v a="$4" -v mode="${5:-}" '
    NR > a && $1 == e && $2 == k && $3 == r {
      if (e == "end" && mode != "any" && $4 != "ok") next
      print (mode == "any" ? $0 : NR)
      found = 1
      exit
    }
    END { exit !found }'
}

job_line() {
  tool jobs | job_pick "$1" "$2" "$3" "${4:-0}"
}

log_epoch() {
  case $(uname) in
    Darwin) date -j -u -f '%Y-%m-%dT%H:%M:%S' "${1%.*}" +%s ;;
    *) date -u -d "$1" +%s ;;
  esac
}

job_start_since() {
  job_start_time=$(log_since "$3" | awk -v kind="$1" -v root="$2" '
    $2 == "job" && $3 == "start" && $4 == kind && $5 == root { print $1; exit }')
  [ -n "$job_start_time" ]
}

job_end_after_start() {
  awk -v kind="$1" -v root="$2" '
    $2 != "job" || $4 != kind || $5 != root { next }
    $3 == "start" { started = 1 }
    started && $3 == "end" {
      status = $6
      for (i = 7; i <= NF; i++) status = status " " $i
      print $1, status
      found = 1
      exit
    }
    END { exit !found }'
}

job_since() {
  log_since "$3" | job_end_after_start "$1" "$2"
}

job_end_any() {
  tool jobs | job_pick end "$1" "$2" "${3:-0}" any
}

# yes_no <command...>: "yes" when the command succeeds, else "no".
yes_no() { if "$@" >/dev/null 2>&1; then echo yes; else echo no; fi; }

# side_env <run-dir>: the adapter's environment for a run folder (its own state dir and HOME). Makes nothing;
# make_side_dirs creates the two folders once the run folder is fresh and, when $SIDE is tessera, writes the home's
# ccting off switch (ccting_config). Fails when a folder or the file cannot be made.
side_env() {
  export PARITY_FORK="$PARITY_WORK/fork" PARITY_STATE="$1/state" PARITY_HOME="$1/home"
}
make_side_dirs() {
  mkdir "$PARITY_STATE" && mkdir "$PARITY_HOME" || return 1
  [ "$SIDE" != tessera ] || ccting_config "$PARITY_HOME"
}


# require_release_bin <who>: returns 0 when TESSERA_BIN is an executable file with no local symbol; else prints one
# line on stderr and returns 3, the adapter's "not built" code. A counted run is judged on the binary users get, so a debug build is refused.
# The message names `make bin-release`, which builds the release binary target/release/ccting.
# The workspace's [profile.release] sets strip = "symbols" (Cargo.toml); a binary whose `nm -U` lists a symbol with a
# lowercase type letter (a local symbol) is taken for a debug build. The mark travels with a copied binary.
# nm's per-architecture header lines (`<file> (for architecture x):`) and blank lines carry no address and are skipped.
require_release_bin() {
  _rb_bin=${TESSERA_BIN:-}
  if [ ! -f "$_rb_bin" ] || [ ! -x "$_rb_bin" ]; then _rb_why='not an executable file'
  elif ! _rb_syms=$(nm -U "$_rb_bin" 2>/dev/null); then _rb_why='nm cannot read it'
  elif printf '%s\n' "$_rb_syms" |
    awk '/\):$/ { next } $1 ~ /^[0-9a-f]+$/ && $2 ~ /^[a-z]$/ { found = 1; exit } END { exit !found }'; then
    _rb_why='has local symbols: a debug build'
  else return 0
  fi
  echo "$1: a counted run needs a release TESSERA_BIN (make bin-release builds target/release/ccting); ${_rb_bin:-unset}: $_rb_why" >&2
  return 3
}

state_listing() {
  [ -d "$1" ] || return 0
  (cd "$1" && find . -type f | sed 's|^\./||' | LC_ALL=C sort | while IFS= read -r _n; do
    printf '%s\t%s\t%s\n' "$_n" "$(wc -c <"$_n" | tr -d ' ')" "$(shasum -a 256 "$_n" | cut -d ' ' -f 1)"
  done)
}
