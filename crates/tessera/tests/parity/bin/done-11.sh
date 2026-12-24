#!/bin/sh
# The Done 11 check: Tessera against the Xiu contract (docs/SPEC-ting-server.md, "Answers for Xiu"
# and "Answers for Xiu: Parts B and C"), on the small fixture done/xiu/fixture. This script asks; harness_done_11
# (done/xiu/run_done_11.rs) judges.
#
#   crates/tessera/tests/parity/bin/done-11.sh [--out FILE]
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera; a relative path is made absolute, since the calls run
# in the fixture repo); harness.conf's PARITY_WORK.
#
# Steps, in the run root PARITY_WORK/runs/done-11 (refused when it exists, as every run root is; its copy of the
# fixture, repos/, is removed and the server stopped when the run ends):
#   copy done/xiu/fixture to repos/xiu as a one-commit git repo and build its index; with CCTING_MCP_TOOLS naming
#   the ten Xiu tools, make the contract's botlink calls, one per case, copying the files a case names right after its
#   call and hashing them with shasum (outside Tessera):
#     tree.before, index.before; botlink list; index.after_list;
#     reads: a1_id, a1_name, a1_candidates, a1_unindexed, a2_file, and each of a3, a3_bad, b1, b2, b3, c1, c2, c3
#       whose tool list.json names; tree.after_reads, index.after_reads;
#     edit 1 (a line prepended to src/shapes.rs); tree.after_edit1; a1_stale, a2_stale; tree.after_stale;
#     edit 2 (a function appended to src/shapes.rs); tree.after_edits; a4_changed, a1_after_changed; tree.after_all;
#     then the ten CLI forms with --json, after every digest, so a form that writes cannot touch a window.
#   A tree digest covers every file outside the index folder .ccting/ (.git/ included); an index digest covers
#   .ccting/ without its *-shm files.
# Then harness_done_11, once, through bin/rust-step.sh (`ccjin run --live tessera-parity-done-11`, a receipt under
# validation/jin/): it judges every requirement and writes the DONE-11 report.
#
# Writes, under PARITY_WORK/done-11 (refused, exit 2, when it exists, so a run never mixes with an earlier run's
# answers: move the earlier folder away first): answers/ (facts.tsv, list.json, calls/<case>.json,
# bytes/<case>/<path>, manifest/<digest key>.txt, cli/<command>.out and cli/<command>.err), calls.err (the list's and
# every botlink call's stderr), index.txt and done-11.log; and the report at --out FILE (its folder is made; default
# DONE-11.md there), whose path ends the last line printed.
#
# The last lines printed are the Rust step's summary, `done-11: judged <n> requirements plus <d> diagnostic: <p> PASS,
# <f> FAIL, <r> by review`, then the report's path.
#
# Exit codes (rust-step.sh's rule): 0 no requirement failed (each passed, is judged by review or is a diagnostic); 1 a
# step failed (the copy, the index, or a Rust step that broke or printed no summary line); 2 a usage error (any
# argument but --out FILE) or an existing folder; 3 a TESSERA_BIN that is not a release build; 4 a requirement failed
# (the report names it and its owner).
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: bin/done-11.sh [--out FILE]'
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; out=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin done-11 || exit $?
# Absolute, since every call runs from inside the fixture repo.
case "$TESSERA_BIN" in /*) ;; *) TESSERA_BIN="$PWD/$TESSERA_BIN" ;; esac
dir="$PARITY_WORK/done-11"
[ ! -e "$dir" ] || { echo "done-11: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ -n "$out" ] || out="$dir/DONE-11.md"
# Absolute, since the Rust step runs from the repo root and a relative --out names the caller's folder.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
answers="$dir/answers"
facts="$answers/facts.tsv"
errs="$dir/calls.err"
SIDE=tessera
mkdir -p "$answers/calls" "$answers/cli" "$answers/manifest" "$(dirname "$out")" || exit 1
# Every Xiu tool by its MCP name, so tools/list shows each one Tessera registers (the default surface lists
# explore alone).
export CCTING_MCP_TOOLS=symbol,symbols_in,parse_check,changed,references,reachable,orphaned_by,module_path,imports,inline_check

# ting <args...>: the release binary in the repo, under tool/tessera.sh's sandbox environment (the run's HOME, with
# XDG_CONFIG_HOME under it, and state dir, so `tool stop` stops the server it starts; without CODETEAM_SESSION or
# CCTING_TOKENS_SAVED, which would turn the tokens-saved line on). Not `tool cli`: the adapter unwraps botlink's MCP
# result to its text and gives its child no stdin, and this check judges the raw result and feeds parse-check its
# stdin.
ting() {
  (cd "$repo" && env -u CODETEAM_SESSION -u CCTING_TOKENS_SAVED HOME="$PARITY_HOME" \
    XDG_CONFIG_HOME="$PARITY_HOME/.config" CCTING_STATE_DIR="$PARITY_STATE" \
    NO_COLOR=1 CCTING_TELEMETRY=0 DO_NOT_TRACK=1 CCTING_NO_UPDATE_CHECK=1 CCTING_BUILDER_EXIT_GRACE_MS=0 \
    "$TESSERA_BIN" "$@")
}

# keep <case> <path>: the case's copy of repo file <path> and its hash fact.
keep() {
  mkdir -p "$answers/bytes/$1/$(dirname "$2")" && cp "$repo/$2" "$answers/bytes/$1/$2" &&
    fact "$facts" "hash.$1.$2" "$(shasum -a 256 <"$answers/bytes/$1/$2" | cut -d ' ' -f 1)"
}

# call <case> <mcp name> <arguments, without projectPath> [path...]: one botlink call, its exit fact, then the copies.
call() {
  _case=$1; _name=$2; _args=$3; shift 3
  echo "--- $_case ---" >>"$errs"
  ting botlink call "$_name" "{\"projectPath\":\"$repo\",$_args}" >"$answers/calls/$_case.json" 2>>"$errs" </dev/null
  fact "$facts" "call.$_case.exit" $?
  for _path in "$@"; do keep "$_case" "$_path"; done
}

# call_listed <case> <mcp name> <arguments>: the call, only when list.json names the tool.
call_listed() { if grep -q "\"$2\"" "$answers/list.json"; then call "$@"; fi; }

# cli_form <command> <args...>: the CLI form in the repo, with --json; its stdout, its stderr and its exit fact.
cli_form() {
  _cmd=$1
  ting "$@" --json >"$answers/cli/$_cmd.out" 2>"$answers/cli/$_cmd.err" </dev/null
  fact "$facts" "cli.$_cmd.exit" $?
}

# cli_stdin <command> <file> <args...>: cli_form with the repo file <file> on stdin.
cli_stdin() {
  _cmd=$1; _in=$2; shift 2
  ting "$_cmd" "$@" --json <"$repo/$_in" >"$answers/cli/$_cmd.out" 2>"$answers/cli/$_cmd.err"
  fact "$facts" "cli.$_cmd.exit" $?
}

# digest <tree.*|index.*>: the fact <key>, one sha256 of the manifest answers/manifest/<key>.txt, which holds each
# file's shasum line, files in C order of their paths: for a tree.* key every file outside the index folder .ccting/
# (.git/ included), for an index.* key .ccting/ without its *-shm files.
digest() {
  _manifest="$answers/manifest/$1.txt"
  (cd "$repo" && case "$1" in
    tree.*) find . -type f ! -path './.ccting/*' ;;
    index.*) find ./.ccting -type f ! -name '*-shm' ;;
  esac | LC_ALL=C sort | while IFS= read -r _f; do shasum -a 256 "$_f"; done) >"$_manifest"
  fact "$facts" "$1" "$(shasum -a 256 <"$_manifest" | cut -d ' ' -f 1)"
}

# ask: the whole call sequence. A subshell, since own_run's exit trap belongs to the shell that owns the run.
ask() (
  run="$PARITY_WORK/runs/done-11"
  side_env "$run"
  version=$(tool version) ||
    { rc=$?; echo "done-11: tessera: not built (adapter exit $rc); no answers written" >&2; exit "$rc"; }
  own_run "$run" repos
  make_side_dirs || exit 1
  echo "done-11: run folder $run"
  repo="$run/repos/xiu"
  { mkdir -p "$repo" && cp -Rp "$PARITY_DIR/done/xiu/fixture/." "$repo/" && git -C "$repo" init --quiet &&
    git -C "$repo" add -A &&
    git -C "$repo" -c user.name=parity -c user.email=parity@localhost -c commit.gpgsign=false commit --quiet -m fixture
  } || { echo "done-11: cannot copy the fixture to $repo" >&2; exit 1; }
  fact "$facts" version "$(printf '%s\n' "$version" | head -1)"
  fact "$facts" repo "$repo"
  capture "$dir/index.txt" tool index "$repo" || { echo "done-11: the index failed: $dir/index.txt" >&2; exit 1; }

  digest tree.before
  digest index.before
  echo "--- list ---" >>"$errs"
  ting botlink list >"$answers/list.json" 2>>"$errs" </dev/null
  digest index.after_list
  call a1_id symbol '"symbol":"src/shapes.rs::Circle"' src/shapes.rs
  call a1_name symbol '"symbol":"make_circle"' src/shapes.rs
  call a1_candidates symbol '"symbol":"draw"' src/shapes.rs src/other.rs
  call a1_unindexed symbol '"symbol":"notes.txt::Notes"' notes.txt
  call a2_file symbols_in '"file":"src/shapes.rs"' src/shapes.rs
  # The content's \n stays two characters here: JSON's escape for the newline.
  call_listed a3 parse_check '"path":"src/shapes.rs","content":"pub fn ok() {}\n"'
  call_listed a3_bad parse_check '"path":"src/shapes.rs","content":"pub fn broken( {\n"'
  helper='"id":"src/other.rs::helper","symbol":"src/other.rs::helper"'
  call_listed b1 references "$helper" src/other.rs
  call_listed b2 reachable "$helper" src/other.rs
  call_listed b3 orphaned_by '"symbols":["src/other.rs::wrap"]'
  call_listed c1 module_path '"file":"src/shapes.rs","language":"rust"'
  call_listed c2 imports '"file":"src/other.rs"'
  call_listed c3 inline_check '"id":"src/shapes.rs::make_circle","symbol":"src/shapes.rs::make_circle"'
  digest tree.after_reads
  digest index.after_reads

  # Edit 1, with no changed call: one line prepended, so every symbol moves down a line.
  { printf '%s\n' '// edited by done-11'; cat "$repo/src/shapes.rs"; } >"$run/shapes.rs" &&
    mv "$run/shapes.rs" "$repo/src/shapes.rs" || exit 1
  digest tree.after_edit1
  call a1_stale symbol '"symbol":"src/shapes.rs::Circle"' src/shapes.rs
  call a2_stale symbols_in '"file":"src/shapes.rs"' src/shapes.rs
  digest tree.after_stale
  # Edit 2: a new function, which only a re-read after the changed call can find.
  printf '\npub fn added_later() -> u8 {\n    7\n}\n' >>"$repo/src/shapes.rs" || exit 1
  digest tree.after_edits
  call a4_changed changed '"paths":["src/shapes.rs","notes.txt","../outside.rs"]'
  call a1_after_changed symbol '"symbol":"src/shapes.rs::added_later"' src/shapes.rs
  digest tree.after_all

  # The CLI forms come last, so a served `changed` form cannot touch any digest window.
  cli_form symbol make_circle
  cli_form symbols-in src/shapes.rs
  cli_stdin parse-check src/shapes.rs src/shapes.rs
  cli_form changed src/shapes.rs
  cli_form references src/other.rs::helper
  cli_form reachable src/other.rs::helper
  cli_form orphaned-by src/other.rs::wrap
  cli_form module-path src/shapes.rs rust
  cli_form imports src/other.rs
  cli_form inline-check src/shapes.rs::make_circle
)

ask || exit $?

# The Rust step; rust-step.sh prints its summary line and maps its outcome to this script's exit.
PARITY_DONE11_ANSWERS=$answers PARITY_DONE11_REPORT=$out
export PARITY_DONE11_ANSWERS PARITY_DONE11_REPORT
sh "$PARITY_DIR/bin/rust-step.sh" done-11 tessera-parity-done-11 "$dir/done-11.log"
rc=$?
case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
echo "done-11: report in $out"
exit "$rc"
