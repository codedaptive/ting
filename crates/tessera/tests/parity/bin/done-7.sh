#!/bin/sh
# The Done 7 check, the CLI through the server (done/served/; MISSION Done 7, server spec rule 39): every ccting
# command asks the one server and none opens an index itself. Each command runs twice on the same fixture, plainly
# and then under macOS sandbox-exec with done/served/deny-ccting.sb denying the fixture's .ccting to the CLI
# process; the plain run starts the machine server outside the sandbox, so a command the server answers answers the
# same, and one that opens the index itself fails to read it.
#
#   crates/tessera/tests/parity/bin/done-7.sh [--drive-only] [--work DIR]
#
# DIR defaults to PARITY_WORK/runs/done-7 (harness.conf) and is refused (exit 2), before anything is made, when it
# exists or is over 82 bytes: the server's state socket, DIR/state/server.sock (18 bytes past DIR), must fit its
# 100-byte limit (crates/server-host/src/daemon/server_paths_for_state_dir.rs).
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera). Every ccting call runs under `env -i` with only PATH,
# HOME=DIR/home, XDG_CONFIG_HOME=DIR/home/.config, CCTING_STATE_DIR=DIR/state (the state socket's folder),
# TMPDIR=DIR/tmp, NO_COLOR=1, CCTING_TELEMETRY=0, DO_NOT_TRACK=1, CCTING_NO_UPDATE_CHECK=1 and
# CCTING_BUILDER_EXIT_GRACE_MS=0, so the run's server, registry, indexes and config are its own, no CODETEAM_SESSION
# or CCTING_TOKENS_SAVED (either would turn the tokens-saved line on) reaches it, and the real home is never touched;
# DIR/home/.config/ccting/config.toml turns the line off (ccting_config, bin/ccting_config.sh). Its cwd is the row's
# fixture root.
#
# Off macOS (no Darwin or no /usr/bin/sandbox-exec) nothing is driven: with --drive-only the reason is printed (exit
# 6); else the Rust step runs with PARITY_DONE_7_NOT_RUN set to the reason, so it judges every answer NOT RUN and
# leaves a receipt.
#
# Steps (the evidence, EV = DIR/evidence, is what done/served/run_done_7.rs judges):
#   1. DIR/repos/fixture: a git repo on main; commit 1 adds src/app/a.ts and src/a.rs (alpha calls beta, the trait
#      Shape with Square, the cycle ping/pong), commit 2 appends gamma (calls beta) to src/a.rs. It is copied, before
#      any index, to DIR/repos/template, then `ccting init -y` builds its index (EV/init.txt, which the judge ignores).
#   2. The control: `/bin/cat` of the fixture's first .ccting/*.db, plainly (EV/control/plain.code) and under the
#      profile (EV/control/sandboxed.code and sandboxed.err): the profile must deny it.
#   3. Each row of done/served/commands.tsv, in file order (its header gives the columns): class not-run is skipped;
#      same and exit run on the fixture; fresh runs each side on its own copy of the template, DIR/repos/<id>-plain
#      and DIR/repos/<id>-sandboxed, indexed plainly first with `init -y` (EV/<id>/<side>-init.txt, which the judge
#      ignores) unless the word is init. The plain run, then at once the sandboxed run: EV/<id>/plain.out, plain.err,
#      plain.code and sandboxed.out, sandboxed.err, sandboxed.code (the exit code and a newline). `<repo>` in an
#      argument is the side's root; the row's stdin file (under done/served/) or /dev/null is its stdin.
#   4. Unless --drive-only: the Rust step, harness_done_7, once through bin/rust-step.sh (`ccjin run --live
#      tessera-parity-done-7`, a receipt under validation/jin/), logged to DIR/step.log; it judges the control and
#      each row, writes DIR/VERDICT-done-7.txt and prints `done-7: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT
#      RUN`, which rust-step.sh prints and maps to this script's exit; then the verdict is printed.
# On any exit after DIR is made for the drive, the daemon is stopped once and DIR/repos, DIR/state, DIR/home and
# DIR/tmp are removed; DIR/evidence, the log and the verdict stay.
#
# Exit codes (rust-step.sh's rule): 0 every verdict PASS (or --drive-only, after step 3); 1 a step failed (the
# fixture, an index set-up, a Rust step that broke or printed no summary line); 2 a usage error, an existing DIR or a
# DIR over 82 bytes; 3 a TESSERA_BIN that is not a release build; 4 a verdict FAILs; 6 no verdict FAILs but one is
# NOT RUN (off macOS, or a not-run row).
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: bin/done-7.sh [--drive-only] [--work DIR]'
drive_only=0
dir=""
while [ $# -gt 0 ]; do
  case "$1" in
    --drive-only) drive_only=1 ;;
    --work) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; dir=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/bin/done_7_routing.sh"
require_release_bin done-7 || exit $?
[ -n "$dir" ] || dir="$PARITY_WORK/runs/done-7"
case "$dir" in /*) ;; *) dir="$PWD/$dir" ;; esac
[ ! -e "$dir" ] || { echo "done-7: $dir exists; move it away for a fresh run" >&2; exit 2; }
dir_bytes=$(printf %s "$dir" | wc -c)
[ "$dir_bytes" -le 82 ] || {
  echo "done-7: $dir is $((dir_bytes)) bytes; its state socket $dir/state/server.sock would pass the 100-byte" \
    "limit: use a run dir of at most 82 bytes" >&2
  exit 2
}
ev="$dir/evidence"
served="$PARITY_DIR/done/served"
fixture="$dir/repos/fixture"
template="$dir/repos/template"
sandbox_exec=/usr/bin/sandbox-exec

# rust_step: the Rust step through rust-step.sh, then the verdict; exits with rust-step.sh's code (any but 0, 4 and
# 6 is 1).
rust_step() {
  verdict="$dir/VERDICT-done-7.txt"
  PARITY_DONE_7_VERDICT=$verdict
  export PARITY_DONE_7_VERDICT
  sh "$PARITY_DIR/bin/rust-step.sh" done-7 tessera-parity-done-7 "$dir/step.log"
  rc=$?
  case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
  [ ! -f "$verdict" ] || cat "$verdict"
  exit "$rc"
}

os=$(uname -s)
if [ "$os" != Darwin ] || [ ! -x "$sandbox_exec" ]; then
  PARITY_DONE_7_NOT_RUN="sandbox-exec is macOS only: $os has none"
  export PARITY_DONE_7_NOT_RUN
  if [ "$drive_only" = 1 ]; then echo "done-7: NOT RUN: $PARITY_DONE_7_NOT_RUN"; exit 6; fi
  mkdir -p "$(dirname "$dir")" && mkdir "$dir" || exit 2
  rust_step
fi

g() { git -c user.name=parity -c user.email=parity@localhost -c commit.gpgsign=false "$@"; }
fail() { echo "done-7: $*" >&2; exit 1; }
# confine <root> <command...>: the command under the profile, with <root>'s .ccting denied by both its paths.
confine() {
  _croot=$1; shift
  _phys=$(cd "$_croot" && pwd -P) || return 1
  "$sandbox_exec" -D INDEX="$_croot/.ccting" -D INDEX_PHYSICAL="$_phys/.ccting" \
    -D GITIGNORE="$_croot/.ccting/.gitignore" -D GITIGNORE_PHYSICAL="$_phys/.ccting/.gitignore" \
    -f "$served/deny-ccting.sb" "$@"
}
# side <plain|sandboxed> <root> <args...>: ccting with <args> in this run's own environment, cwd <root>; sandboxed
# runs it under the profile for <root>.
side() {
  _side=$1 _root=$2; shift 2
  set -- env -i PATH="$PATH" HOME="$dir/home" XDG_CONFIG_HOME="$dir/home/.config" CCTING_STATE_DIR="$dir/state" \
    TMPDIR="$dir/tmp" NO_COLOR=1 \
    CCTING_TELEMETRY=0 DO_NOT_TRACK=1 CCTING_NO_UPDATE_CHECK=1 CCTING_BUILDER_EXIT_GRACE_MS=0 \
    "$TESSERA_BIN" "$@"
  [ "$_side" = plain ] || set -- confine "$_root" "$@"
  (cd "$_root" && "$@")
}
# ask <side> <root> <id> <word> <stdin-file> <args>: one run of a row, its answer in EV/<id>/<side>.out, .err and
# .code. <args> is split on single spaces (`-` for none), `<repo>` in each argument replaced by <root>.
ask() {
  _out="$ev/$3/$1" _aside=$1 _aroot=$2 _word=$4 _in=$5 _args=$6
  [ "$_args" != - ] || _args=""
  _ifs=$IFS; IFS=' '; set -f
  # shellcheck disable=SC2086
  set -- $_args
  IFS=$_ifs; set +f
  _n=$#
  while [ "$_n" -gt 0 ]; do
    _a=$1; shift
    case "$_a" in *'<repo>'*) _a="${_a%%<repo>*}$_aroot${_a#*<repo>}" ;; esac
    set -- "$@" "$_a"
    _n=$((_n - 1))
  done
  case "$_word" in builder | worker) index_hashes "$_aroot" "$_out.before" ;; esac
  case "$_word" in
    builder) held_run "$dir/state" "$dir/tmp/held" "$_out" side "$_aside" "$_aroot" "$_word" "$@" ;;
    *)
      side "$_aside" "$_aroot" "$_word" "$@" <"$_in" >"$_out.out" 2>"$_out.err"
      echo "$?" >"$_out.code" ;;
  esac
  case "$_word" in builder | worker) index_hashes "$_aroot" "$_out.after" ;; esac
}
# fresh_root <id> <side> <word>: a copy of the template for one side of a fresh row, indexed plainly unless the word
# is init; prints its path.
fresh_root() {
  _froot="$dir/repos/$1-$2"
  cp -R "$template" "$_froot" || fail "$1: cannot copy the template to $_froot"
  if [ "$3" != init ]; then
    capture "$ev/$1/$2-init.txt" side plain "$_froot" init -y "$_froot" ||
      fail "$1: the $2 copy's index failed: $ev/$1/$2-init.txt"
  fi
  echo "$_froot"
}

finish() {
  _rc=$1
  trap - 0
  trap '' HUP INT TERM
  side plain "$dir" daemon --stop </dev/null >/dev/null 2>&1
  rm -rf "$dir/repos" "$dir/state" "$dir/home" "$dir/tmp"
  exit "$_rc"
}
mkdir -p "$(dirname "$dir")" && mkdir "$dir" || exit 2
trap 'finish $?' 0
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir "$ev" "$ev/control" "$dir/home" "$dir/state" "$dir/tmp" "$dir/repos" "$fixture" && ccting_config "$dir/home" ||
  fail "cannot make $dir"

# 1. The fixture, its un-indexed template, and its index.
mkdir -p "$fixture/src/app" || fail "cannot make $fixture/src"
printf 'export const A = 1;\n' >"$fixture/src/app/a.ts"
printf '%s\n' 'pub fn alpha() { beta(); }' 'pub fn beta() {}' 'pub trait Shape {}' 'pub struct Square;' \
  'impl Shape for Square {}' 'pub fn ping() { pong(); }' 'pub fn pong() { ping(); }' >"$fixture/src/a.rs"
g -C "$fixture" init -q -b main && g -C "$fixture" add -A && g -C "$fixture" commit -q -m first ||
  fail "cannot commit the fixture's first commit"
printf 'pub fn gamma() { beta(); }\n' >>"$fixture/src/a.rs"
g -C "$fixture" commit -q -am second || fail "cannot commit the fixture's second commit"
cp -R "$fixture" "$template" || fail "cannot copy the fixture to $template"
capture "$ev/init.txt" side plain "$fixture" init -y "$fixture" || fail "the fixture's index failed: $ev/init.txt"

# 2. The control: the profile must deny the index's data, or a passing row would prove nothing.
db=""
for _f in "$fixture/.ccting"/*.db; do [ -f "$_f" ] && { db=$_f; break; }; done
[ -n "$db" ] || fail "no .db under $fixture/.ccting after init"
/bin/cat "$db" </dev/null >/dev/null 2>&1
echo "$?" >"$ev/control/plain.code"
confine "$fixture" /bin/cat "$db" </dev/null >/dev/null 2>"$ev/control/sandboxed.err"
echo "$?" >"$ev/control/sandboxed.code"
echo "  control: plain exit $(cat "$ev/control/plain.code"), sandboxed exit $(cat "$ev/control/sandboxed.code")"

# 3. The rows. Each command's stdin is set on its own line: the loop's stdin is commands.tsv.
tab=$(printf '\t')
while IFS=$tab read -r id word class args stdin _expect _site _reason; do
  case "$id" in '' | '#'*) continue ;; esac
  [ "$class" != not-run ] || continue
  in=/dev/null
  [ "$stdin" = - ] || in="$served/$stdin"
  [ -f "$in" ] || [ "$in" = /dev/null ] || fail "$id: no stdin file $in"
  mkdir "$ev/$id" || fail "cannot make $ev/$id"
  case "$class" in
    same | exit) plain_root=$fixture sandboxed_root=$fixture ;;
    fresh)
      plain_root=$(fresh_root "$id" plain "$word") || exit 1
      sandboxed_root=$(fresh_root "$id" sandboxed "$word") || exit 1 ;;
    *) fail "$id: unknown class '$class' in $served/commands.tsv" ;;
  esac
  ask plain "$plain_root" "$id" "$word" "$in" "$args"
  ask sandboxed "$sandboxed_root" "$id" "$word" "$in" "$args"
  echo "  $id: plain exit $(cat "$ev/$id/plain.code"), sandboxed exit $(cat "$ev/$id/sandboxed.code")"
done <"$served/commands.tsv"
echo "done-7: evidence in $ev"
[ "$drive_only" = 0 ] || exit 0

# 4. The Rust step.
PARITY_DONE_7_EVIDENCE=$ev
export PARITY_DONE_7_EVIDENCE
rust_step
