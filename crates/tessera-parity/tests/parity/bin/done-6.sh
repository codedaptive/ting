#!/bin/sh
# The Done 6 check, the overlay index (done/overlay/): a registered worktree that changed a few files
# over a base is answered from a small index of those files read over the base's index, nothing is copied, and when
# the work lands the base index is updated for the landed files only.
#
#   crates/tessera-parity/tests/parity/bin/done-6.sh [--drive-only] [--work DIR]
#
# DIR defaults to PARITY_WORK/runs/done-6 (harness.conf) and is refused (exit 2), before anything is made, when it
# exists or is over 82 bytes: the server's state socket, DIR/state/server.sock (18 bytes past DIR), must fit its
# 100-byte limit (crates/server-host/src/daemon/server_paths_for_state_dir.rs).
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera). Every ccting call runs with HOME=DIR/home,
# XDG_CONFIG_HOME=DIR/home/.config and CCTING_STATE_DIR=DIR/state, so the run's server, registry, indexes and config
# are its own, and without CODETEAM_SESSION or CCTING_TOKENS_SAVED, which would turn the tokens-saved line on;
# DIR/home/.config/ccting/config.toml turns the line off (ccting_config, bin/ccting_config.sh);
# CCTING_BUILDER_EXIT_GRACE_MS=0 lets the builder exit when the server stops.
#
# Steps (the evidence, EV = DIR/evidence, is what done/overlay/run_done_6.rs judges):
#   1. DIR/repos/base: 200 Rust files src/m<i>.rs (f<i>, and g<i> calling it), one commit, `ccting init -y`; then
#      `ccting daemon --stop` (EV/stop-0.txt) and EV/stamps-init.txt (the base db's files rows, as stamps-before.txt).
#   2. A git worktree DIR/repos/wt on branch work: src/m1.rs rewritten, src/added.rs added, src/m3.rs deleted, all
#      committed; then src/m5.rs rewritten and left uncommitted. No .gitignore, ccting.json or info/exclude is
#      touched: a scope-file change widens the landing's fold to a full rescan. EV/changed.txt: `<A|M|D>\t<path>`.
#   3. `ccting project register <wt> --base <base>` (EV/register.txt): the layer record only, no index yet.
#   4. One MCP call in wt (`botlink call status`, status_call below, EV/ensure.txt) makes the server build the
#      overlay; then wait (120 s) until the overlay db reads layer_kind overlay, no build under way and a recorded commit
#      (EV/overlay-wait.txt says what was read on a timeout).
#   5. The queries (QUERIES below) in wt, and in DIR/repos/fresh, a one-commit repo of wt's files as they are now
#      (tracked and untracked, but not wt's .ccting/) with its own full index: EV/answers/<worktree|fresh>/<name>.txt
#      in lib.sh's capture form; EV/roots.txt.
#   6. `ccting daemon --stop` (the writer checkpoints), then EV/base-state.tsv and EV/overlay-state.tsv (each file under
#      the root's .ccting/: `name\tsize\tsha256`), EV/overlay-kind.txt, EV/overlay-files.txt,
#      EV/overlay-tombstones.txt, EV/pages.txt (`base <bytes>`, `overlay <bytes>`) and EV/stamps-before.txt (the base
#      db's files rows `path|indexed_at|content_hash`). Kept for tracing a count difference, and not judged:
#      EV/overlay.db (a copy of the overlay db, when it exists) and EV/base-unresolved.txt, EV/overlay-unresolved.txt
#      and EV/fresh-unresolved.txt (each db's unresolved_refs, one row per reference).
#   7. The landing: src/m5.rs committed in wt, then base fast-forwarded to work: EV/landed.txt (the paths the landing
#      changed) and EV/landed-head.txt.
#   8. `ccting sync <base>` (EV/sync-base.txt), `ccting checkpoint <base>` (EV/checkpoint-base.txt), the daemon stopped;
#      EV/stamps-after.txt and EV/base-meta-after.txt (the base db's project_metadata, `key|value`).
#   9. The copy-in (server spec rule 11, first bullet), for done-9's process trace and not judged here: a detached git
#      worktree DIR/repos/copy of the landed base, with no registration and no index; one MCP call in it
#      (`botlink call status`, EV/copy-in-ensure.txt) makes the server copy a sibling worktree's index in; then wait
#      (120 s) until its .ccting/<db> exists, <db> being the adapter's db-name (EV/copy-in-wait.txt on a timeout),
#      `query f10 -j` there (EV/copy-in-query.txt), `ccting daemon --stop` (EV/stop-3.txt) and EV/copy-in-state.tsv.
#  10. Unless --drive-only: the Rust step, harness_done_6, once through bin/rust-step.sh (`ccjin run --live
#      tessera-parity-done-6`, a receipt under validation/jin/), logged to DIR/step.log; it judges 8 assertions,
#      writes DIR/VERDICT-done-6.txt and prints `done-6: judged 8 assertions, <f> failed`, which rust-step.sh prints
#      and maps to this script's exit; then the verdict is printed.
# On any exit the daemon is stopped once and DIR/repos, DIR/state and DIR/home are removed; DIR/evidence, the log and
# the verdict stay.
#
# Exit codes (rust-step.sh's rule): 0 every assertion PASS (or --drive-only, after step 9); 1 a step failed (a repo or
# index set-up, a Rust step that broke or printed no summary line); 2 a usage error, an existing DIR or a DIR over 82
# bytes; 3 a TESSERA_BIN that is not a release build; 4 judged with a FAIL.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: bin/done-6.sh [--drive-only] [--work DIR]'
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
require_release_bin done-6 || exit $?
# The index db's file name, from the adapter (ccting.db).
db_name=$(TESSERA_BIN="$TESSERA_BIN" "$PARITY_DIR/tool/tessera.sh" db-name)
[ -n "$dir" ] || dir="$PARITY_WORK/runs/done-6"
case "$dir" in /*) ;; *) dir="$PWD/$dir" ;; esac
[ ! -e "$dir" ] || { echo "done-6: $dir exists; move it away for a fresh run" >&2; exit 2; }
dir_bytes=$(printf %s "$dir" | wc -c)
[ "$dir_bytes" -le 82 ] || {
  echo "done-6: $dir is $((dir_bytes)) bytes; its state socket $dir/state/server.sock would pass the 100-byte" \
    "limit: use a run dir of at most 82 bytes" >&2
  exit 2
}
ev="$dir/evidence"
base="$dir/repos/base"
wt="$dir/repos/wt"
fresh="$dir/repos/fresh"

# ct <args...>: ccting in this run's own environment.
ct() {
  env -u CODETEAM_SESSION -u CCTING_TOKENS_SAVED HOME="$dir/home" XDG_CONFIG_HOME="$dir/home/.config" \
    CCTING_STATE_DIR="$dir/state" NO_COLOR=1 CCTING_TELEMETRY=0 DO_NOT_TRACK=1 CCTING_NO_UPDATE_CHECK=1 \
    CCTING_BUILDER_EXIT_GRACE_MS=0 "$TESSERA_BIN" "$@"
}
# status_call <root>: `botlink call status` for <root>.
status_call() { ct botlink call status "{\"projectPath\":\"$1\"}"; }
g() { git -c user.name=parity -c user.email=parity@localhost -c commit.gpgsign=false "$@"; }
# in_dir <dir> <command...>: the command with its cwd in <dir>.
in_dir() ( cd "$1" || exit 1; shift; "$@" )
fail() { echo "done-6: $*" >&2; exit 1; }

finish() {
  _rc=$1
  trap - 0
  trap '' HUP INT TERM
  ct daemon --stop >/dev/null 2>&1
  rm -rf "$dir/repos" "$dir/state" "$dir/home"
  exit "$_rc"
}
mkdir -p "$(dirname "$dir")" && mkdir "$dir" || exit 2
trap 'finish $?' 0
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir "$ev" "$dir/home" "$dir/state" "$dir/repos" "$base" "$base/src" && ccting_config "$dir/home" ||
  fail "cannot make $dir"

# live_meta <db> <key>: one project_metadata value of a db the server has open, read only (empty when the db or the
# key is absent).
live_meta() {
  [ -f "$1" ] || return 0
  sqlite3 -readonly "$1" "select value from project_metadata where key = '$2'" 2>/dev/null
}
# rows <db> <sql>: the query's rows in sqlite3's default form, from a db whose server has stopped (nothing when the db
# is absent). Opened immutable: a WAL db opened read only needs its -shm file, which the stopped writer removed with
# its checkpoint, and with no writer left the file as it is on disk is the whole index.
rows() {
  [ -f "$1" ] || return 0
  sqlite3 "file:$1?immutable=1" "$2"
}
# state_listing <root>: each file under <root>/.ccting, `name\tsize\tsha256`, sorted by name.
state_listing() {
  [ -d "$1/.ccting" ] || return 0
  (cd "$1/.ccting" && find . -type f | sed 's|^\./||' | LC_ALL=C sort | while IFS= read -r _n; do
    printf '%s\t%s\t%s\n' "$_n" "$(wc -c <"$_n" | tr -d ' ')" "$(shasum -a 256 "$_n" | cut -d ' ' -f 1)"
  done)
}
# db_bytes <db>: page_count * page_size (0 when the db is absent).
db_bytes() {
  if [ -f "$1" ]; then rows "$1" 'select page_count * page_size from pragma_page_count(), pragma_page_size()'
  else echo 0; fi
}
wt_db="$wt/.ccting/$db_name"
base_db="$base/.ccting/$db_name"
fresh_db="$fresh/.ccting/$db_name"
overlay_ready() {
  [ "$(live_meta "$wt_db" layer_kind)" = overlay ] && [ -z "$(live_meta "$wt_db" overlay_build_under_way)" ] &&
    [ -n "$(live_meta "$wt_db" indexed_at_commit)" ]
}

# QUERIES: one `<name>|<ccting arguments>` per line, asked in each root.
QUERIES='query-h1|query h1 -j
query-f3|query f3 -j
query-added|query added -j
query-dirty5|query dirty5 -j
callers-f2|callers f2 -j
callers-g7|callers g7 -j
callees-g1|callees g1 -j
impact-f1|impact f1 -d 2 -j
query-f10|query f10 -j'
# ask_all <side> <root>: every query in <root>, each answer to EV/answers/<side>/<name>.txt.
ask_all() {
  printf '%s\n' "$QUERIES" | while IFS='|' read -r _name _args; do
    # The arguments are split on spaces on purpose: none holds one.
    # shellcheck disable=SC2086
    capture "$ev/answers/$1/$_name.txt" in_dir "$2" ct $_args
  done
}

# 1. The base.
i=1
while [ "$i" -le 200 ]; do
  printf 'pub fn f%s() -> u32 { %s }\npub fn g%s() -> u32 { f%s() + 1 }\n' "$i" "$i" "$i" "$i" >"$base/src/m$i.rs"
  i=$((i + 1))
done
g -C "$base" init -q -b main && g -C "$base" add -A && g -C "$base" commit -q -m base || fail "cannot commit the base"
base_commit=$(git -C "$base" rev-parse HEAD)
capture "$ev/init-base.txt" ct init -y "$base" || fail "the base index failed: $ev/init-base.txt"
ct daemon --stop >"$ev/stop-0.txt" 2>&1
rows "$base_db" 'select path, indexed_at, content_hash from files order by path' >"$ev/stamps-init.txt"

# 2. The worktree and its changes.
g -C "$base" worktree add -q -b work "$wt" || fail "cannot add the worktree"
printf 'pub fn f1() -> u32 { 100 }\npub fn g1() -> u32 { f1() + f2() }\npub fn h1() -> u32 { g1() }\n' >"$wt/src/m1.rs"
printf 'pub fn added() -> u32 { g7() }\n' >"$wt/src/added.rs"
g -C "$wt" rm -q src/m3.rs && g -C "$wt" add -A && g -C "$wt" commit -q -m work || fail "cannot commit the work"
printf 'pub fn f5() -> u32 { 55 }\npub fn dirty5() -> u32 { f5() }\n' >"$wt/src/m5.rs"
{ git -C "$wt" diff --no-renames --name-status "$base_commit"
  git -C "$wt" ls-files -o --exclude-standard | sed 's/^/A	/'; } | LC_ALL=C sort -t '	' -k 2 >"$ev/changed.txt"

# 3 and 4. The overlay: registered, then built by the server on the first call that names it.
capture "$ev/register.txt" ct project register "$wt" --base "$base"
capture "$ev/ensure.txt" in_dir "$wt" status_call "$wt"
wait_until 120 overlay_ready || printf 'timeout after 120 s: db %s, layer_kind "%s", overlay_build_under_way "%s", indexed_at_commit "%s"\n' \
  "$([ -f "$wt_db" ] && echo present || echo absent)" "$(live_meta "$wt_db" layer_kind)" \
  "$(live_meta "$wt_db" overlay_build_under_way)" "$(live_meta "$wt_db" indexed_at_commit)" >"$ev/overlay-wait.txt"

# 5. The answers: the worktree's, and a fresh full index's of the same files.
ask_all worktree "$wt"
mkdir "$fresh" || fail "cannot make $fresh"
# The overlay's .ccting/ holds no .gitignore of its own, so git lists the index there as untracked: not copied.
git -C "$wt" ls-files -co --exclude-standard | grep -v '^\.ccting/' | while IFS= read -r p; do
  mkdir -p "$fresh/$(dirname "$p")" && cp -p "$wt/$p" "$fresh/$p" || exit 1
done || fail "cannot copy the worktree's files to $fresh"
g -C "$fresh" init -q -b main && g -C "$fresh" add -A && g -C "$fresh" commit -q -m fresh || fail "cannot commit fresh"
capture "$ev/init-fresh.txt" ct init -y "$fresh" || fail "the fresh index failed: $ev/init-fresh.txt"
ask_all fresh "$fresh"
printf 'worktree %s\nfresh %s\n' "$wt" "$fresh" >"$ev/roots.txt"

# 6. The state, with the server stopped so each db is checkpointed.
ct daemon --stop >"$ev/stop-1.txt" 2>&1
# Kept for tracing, not judged: a failed copy leaves the dumps below and fails no step.
[ ! -f "$wt_db" ] || cp -p "$wt_db" "$ev/overlay.db"
unresolved='select file_path, line, col, reference_name, reference_kind, from_node_id, status, candidates
  from unresolved_refs order by file_path, line, col, reference_name'
rows "$base_db" "$unresolved" >"$ev/base-unresolved.txt"
rows "$wt_db" "$unresolved" >"$ev/overlay-unresolved.txt"
rows "$fresh_db" "$unresolved" >"$ev/fresh-unresolved.txt"
state_listing "$base" >"$ev/base-state.tsv"
state_listing "$wt" >"$ev/overlay-state.tsv"
rows "$wt_db" "select value from project_metadata where key = 'layer_kind'" >"$ev/overlay-kind.txt"
rows "$wt_db" 'select path from files order by path' >"$ev/overlay-files.txt"
rows "$wt_db" 'select path from path_tombstones order by path' >"$ev/overlay-tombstones.txt"
printf 'base %s\noverlay %s\n' "$(db_bytes "$base_db")" "$(db_bytes "$wt_db")" >"$ev/pages.txt"
rows "$base_db" 'select path, indexed_at, content_hash from files order by path' >"$ev/stamps-before.txt"

# 7. The landing.
# Only src/m5.rs: an `add -A` would commit the overlay's index too.
g -C "$wt" commit -q -m dirty src/m5.rs || fail "cannot commit src/m5.rs"
old=$(git -C "$base" rev-parse HEAD)
g -C "$base" merge -q --ff-only work || fail "cannot land work on the base"
git -C "$base" diff --name-only "$old" HEAD >"$ev/landed.txt"
git -C "$base" rev-parse HEAD >"$ev/landed-head.txt"

# 8. The fold into the base.
capture "$ev/sync-base.txt" ct sync "$base"
capture "$ev/checkpoint-base.txt" ct checkpoint "$base"
ct daemon --stop >"$ev/stop-2.txt" 2>&1
rows "$base_db" 'select path, indexed_at, content_hash from files order by path' >"$ev/stamps-after.txt"
rows "$base_db" 'select key, value from project_metadata order by key' >"$ev/base-meta-after.txt"

# 9. The copy-in: a worktree the server has never seen gets a copy of a sibling's index on its first call.
copy="$dir/repos/copy"
g -C "$base" worktree add -q --detach "$copy" || fail "cannot add the copy-in worktree"
capture "$ev/copy-in-ensure.txt" in_dir "$copy" status_call "$copy"
wait_until 120 test -f "$copy/.ccting/$db_name" ||
  echo "timeout after 120 s: no $copy/.ccting/$db_name" >"$ev/copy-in-wait.txt"
capture "$ev/copy-in-query.txt" in_dir "$copy" ct query f10 -j
ct daemon --stop >"$ev/stop-3.txt" 2>&1
state_listing "$copy" >"$ev/copy-in-state.tsv"
echo "done-6: evidence in $ev"
[ "$drive_only" = 0 ] || exit 0

# 10. The Rust step.
verdict="$dir/VERDICT-done-6.txt"
PARITY_DONE_6_EVIDENCE=$ev PARITY_DONE_6_VERDICT=$verdict
export PARITY_DONE_6_EVIDENCE PARITY_DONE_6_VERDICT
sh "$PARITY_DIR/bin/rust-step.sh" done-6 tessera-parity-done-6 "$dir/step.log"
rc=$?
case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
[ ! -f "$verdict" ] || cat "$verdict"
exit "$rc"
