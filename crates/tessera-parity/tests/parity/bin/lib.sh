# Shared by bin/*.sh and scenarios/*.sh (sourced, never run). Needs PARITY_DIR, the crates/tessera-parity/tests/parity folder.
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

# clone_corpus <dest>: a throwaway clone at CORPUS_COMMIT from the local cache. An exclusive mkdir refuses
# existing destinations rather than adopting their contents into this run's cleanup.
clone_corpus() {
  mkdir "$1" && git clone --quiet --no-checkout "$PARITY_WORK/corpus" "$1" &&
    git -C "$1" checkout --quiet --detach "$CORPUS_COMMIT"
}

# wait_until <seconds> <command...>: runs the command every 0.2 s until it succeeds (returns 0) or <seconds> pass
# (returns 1). A scenario waits on the event it needs, never a fixed sleep.
wait_until() {
  _end=$(( $(date +%s) + $1 )); shift
  until "$@" >/dev/null 2>&1; do
    [ "$(date +%s)" -lt "$_end" ] || return 1
    sleep 0.2
  done
}

# job_line <edge> <kind> <root> [after-line]: the 1-based line number in `tool jobs` of the first such job after
# line [after-line] (default 0); fails when there is none yet.
job_line() {
  tool jobs | awk -v e="$1" -v k="$2" -v r="$3" -v a="${4:-0}" \
    'NR > a && $1 == e && $2 == k && $3 == r { print NR; found = 1; exit } END { exit !found }'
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
