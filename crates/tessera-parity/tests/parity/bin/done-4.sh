#!/bin/sh
# The Done 4 check (MISSION item 4, the cold index): the release build of Tessera indexes the pinned corpus from
# nothing in no more wall time than the fork, both with default settings, back to back on the same machine. Four cold
# indexes of one corpus clone, interleaved fork, tessera, tessera, fork, so both sides share the machine's load; each
# run is measured and written as one record, and harness_done_4 judges the records once.
#
#   crates/tessera-parity/tests/parity/bin/done-4.sh
#
# It takes no arguments. Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything
# else is refused, exit 3, before anything is made; this script never builds Tessera); harness.conf's PARITY_WORK,
# FORK_SOURCE and CORPUS_SOURCE (bin/prepare-fork.sh builds the fork at FORK_COMMIT and bin/prepare-corpus.sh makes the
# corpus cache, each only when missing). A relative TESSERA_BIN or PARITY_WORK is taken from the working directory.
#
# Steps, on macOS only (MISSION item 10: no run on Windows or Linux is part of Done; wall, CPU and peak memory are
# read with macOS's own tools and its proc_pid_rusage call):
#   1. The fork and the corpus cache are prepared, both tools must answer `version`, and the run root
#      PARITY_WORK/runs/done-4 is taken (own_run: its exit trap stops the current run's tools and removes the clone and
#      the run folders). One corpus clone at CORPUS_COMMIT, run-root/clone, with no index in it.
#   2. Runs 1 to 4 (fork, tessera, tessera, fork). Each run gets its own copy of the clone, HOME and state dir under
#      run-root/run-<n>, made before its clock starts, and indexes the copy from nothing: the fork with
#      `node PARITY_WORK/fork/dist/bin/codegraph.js init -y .`, Tessera with `TESSERA_BIN init -y .`. Each side gets
#      the same settings, under its own names, and no others but Tessera's XDG_CONFIG_HOME below: HOME, NO_COLOR=1
#      and DO_NOT_TRACK=1; the fork CODEGRAPH_STATE_DIR, CODEGRAPH_TELEMETRY=0 and CODEGRAPH_NO_UPDATE_CHECK=1,
#      Tessera CCTING_STATE_DIR, CCTING_TELEMETRY=0 and CCTING_NO_UPDATE_CHECK=1 (tool/fork.sh's and
#      tool/tessera.sh's sandbox, without their ALLOW_UNSAFE_NODE and BUILDER_EXIT_GRACE_MS: the fork at 4fdda779
#      refuses only a Node below 20, and the exit grace tunes the server's builder, left at its default here); every
#      other CODEGRAPH_*, CCTING_* and TESSERA_* variable, and CODETEAM_SESSION, is removed.
#      Telemetry, Do Not Track and the update check off are the fork's one non-default; Tessera reads none of them.
#      Tessera's runs also get XDG_CONFIG_HOME under their HOME, which holds .config/ccting/config.toml turning its
#      tokens-saved line off (ccting_config, bin/ccting_config.sh; server spec rules 27 and 30), as every parity run
#      of Tessera does.
#      Measured: wall (node's millisecond clock around the command; macOS `date` has whole seconds), user and sys
#      CPU and peak memory, load before and after (sysctl -n vm.loadavg), and files, nodes and edges from the
#      summary lines both tools print (`Indexed <n> files`, `<n> nodes, <n> edges`; `-` when absent). The fork's CPU
#      and peak RSS are its init tree's (/usr/bin/time -l). Tessera's init asks a detached server whose builder does
#      the build, so once the command exits, bin/tessera_rusage.py reads the client's CPU and peak footprint from
#      /usr/bin/time -l and adds the live server's and builder's (proc_pid_rusage), or records why it could not
#      (`not measured: <why>`). Then the run's tools are stopped.
#   3. harness_done_4, once, through bin/rust-step.sh (`ccjin run --live tessera-parity-done-4`, a receipt under
#      validation/jin/), which prints `done-4: judged ...` and maps it to this script's exit; then the verdict is
#      printed.
# Off macOS no run is made and no TESSERA_BIN is needed: the records file holds the one not-run record, and the Rust
# step judges it NOT RUN.
#
# Writes, under PARITY_WORK/done-4 (refused, exit 2, when it exists, as the run root is): runs.tsv, the run records
# in the schema of done/cold_index/read_run_records.rs, after `#` lines naming the corpus commit, the fork commit,
# TESSERA_BIN, the settings, which of them are the fork's non-default and how each side's CPU and peak are measured;
# run-<n>-<side>/ per run: stdout.txt, stderr.txt, time.txt, exit, the state dir's logs and the index's errors.log
# (.codegraph/ for the fork, .ccting/ for Tessera) when there is one, and for Tessera builder-pids.txt (the builder
# pids seen during the run); done-4.log (the Rust step's output); VERDICT-done-4.txt.
#
# Exit codes (rust-step.sh's rule): 0 PASS; 1 a step failed (preparing, cloning, a fork run's user, sys or peak RSS
# unreadable, tessera_rusage.py failing to run, a stop unproven, or a Rust step that broke or printed no summary
# line); 2 a usage error (any argument, or FORK_SOURCE or
# CORPUS_SOURCE not set when the fork or the corpus cache must be made) or an existing folder; 3 a TESSERA_BIN that is
# not a release build, or a tool that is not built (require_tool, the adapter's code); 4 judged FAIL; 6 NOT RUN.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
[ $# -eq 0 ] || { echo 'usage: bin/done-4.sh' >&2; exit 2; }
. "$PARITY_DIR/bin/lib.sh"
[ "$(uname -s)" != Darwin ] || require_release_bin done-4 || exit $?
case "${TESSERA_BIN:-}" in ''|/*) ;; *) TESSERA_BIN=$PWD/$TESSERA_BIN ;; esac
case "$PARITY_WORK" in /*) ;; *) PARITY_WORK=$PWD/$PARITY_WORK ;; esac
dir="$PARITY_WORK/done-4"
run="$PARITY_WORK/runs/done-4"
records="$dir/runs.tsv"
[ ! -e "$dir" ] || { echo "done-4: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ ! -e "$run" ] || { echo "done-4: $run exists; choose a new run location" >&2; exit 2; }

# now_ms: the wall clock in milliseconds.
now_ms() { node -e 'process.stdout.write(String(Date.now()))'; }

# load: the load averages, braces removed (`30.12 28.40 25.01`).
load() { sysctl -n vm.loadavg | tr -d '{}' | awk '{ $1 = $1; print }'; }

# counts <stdout-file>: `files<TAB>nodes<TAB>edges` from the tools' summary lines, the last of each; `-` when absent
# or not a number once its `,` and `.` separators are removed.
counts() {
  awk -v OFS='\t' '
    function n(x) { gsub(/[,.]/, "", x); return x ~ /^[0-9]+$/ ? x : "-" }
    { for (i = 1; i <= NF; i++) {
        if ($i == "Indexed" && $(i + 2) == "files") f = $(i + 1)
        if (i > 1 && $i == "nodes,") nd = $(i - 1)
        if (i > 1 && $i == "edges") ed = $(i - 1)
    } }
    END { print n(f), n(nd), n(ed) }' "$1"
}

# cold_run <order> <side>: one measured cold index; appends its record to $records.
cold_run() {
  r="$run/run-$1"
  e="$dir/run-$1-$2"
  SIDE=$2
  side_env "$r"
  mkdir "$r" "$r/home" "$r/state" "$e" && cp -R "$run/clone" "$r/repo" &&
    { [ "$2" = fork ] || ccting_config "$r/home"; } || { echo "done-4: cannot make run $1" >&2; exit 1; }
  if [ "$2" = fork ]; then
    set -- "$1" "$2" node "$PARITY_FORK/dist/bin/codegraph.js" init -y .
  else
    set -- "$1" "$2" "$TESSERA_BIN" init -y .
  fi
  order=$1 side=$2
  shift 2
  # The watch names builder.pid's pids while the run lasts, so measure can tell a restarted builder.
  if [ "$side" = tessera ]; then
    python3 -I "$PARITY_DIR/bin/tessera_rusage.py" watch "$r/state" "$e/builder-pids.txt" $$ &
    watch_pid=$!
  fi
  load_start=$(load)
  t0=$(now_ms)
  # The inner sh writes the command's own status: macOS /usr/bin/time exits 1 on a signal death without naming the
  # signal, while sh's $? is 128+signal.
  (
    cd "$r/repo" || exit 1
    for v in $(env | awk -F= '/^(CODEGRAPH|CCTING|TESSERA)_[A-Za-z0-9_]*=/ { print $1 }'); do unset "$v"; done
    unset CODETEAM_SESSION
    if [ "$side" = fork ]; then
      set -- CODEGRAPH_STATE_DIR="$r/state" CODEGRAPH_TELEMETRY=0 CODEGRAPH_NO_UPDATE_CHECK=1 "$@"
    else
      set -- XDG_CONFIG_HOME="$r/home/.config" CCTING_STATE_DIR="$r/state" CCTING_TELEMETRY=0 \
        CCTING_NO_UPDATE_CHECK=1 "$@"
    fi
    exec /usr/bin/time -l -o "$e/time.txt" sh -c '"$@"; echo $? >"$0"' "$e/exit" \
      env HOME="$r/home" NO_COLOR=1 DO_NOT_TRACK=1 "$@"
  ) >"$e/stdout.txt" 2>"$e/stderr.txt"
  timer_rc=$?
  t1=$(now_ms)
  load_end=$(load)
  rc=$(cat "$e/exit" 2>/dev/null) || rc=$timer_rc
  wall=$((t1 - t0))
  wall_s=$(printf '%d.%03d' $((wall / 1000)) $((wall % 1000)))
  if [ "$side" = fork ]; then
    cpu=$(awk '$2 == "real" && $4 == "user" && $6 == "sys" { print $3 "\t" $5 }' "$e/time.txt" 2>/dev/null)
    rss=$(awk '/maximum resident set size/ { print $1 }' "$e/time.txt" 2>/dev/null)
    # The fork's init runs in-process and waits for its children, so time.txt holds its whole build.
    [ -n "$cpu" ] && [ -n "$rss" ] ||
      { echo "done-4: run $order: user, sys or peak RSS not in $e/time.txt" >&2; exit 1; }
    measures=$(printf '%s\t%s\t-' "$cpu" "$rss")
  else
    kill "$watch_pid"
    wait "$watch_pid"
    # Read while the server and builder still run: `tool stop` below ends them. A missing client measure is one of
    # measure's not-measured reasons, never an exit.
    measures=$(python3 -I "$PARITY_DIR/bin/tessera_rusage.py" measure "$r/state" "$e/time.txt" \
      "$e/builder-pids.txt") || { echo "done-4: run $order: cannot measure the tessera CPU and peak" >&2; exit 1; }
  fi
  printf 'run\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$order" "$side" "$rc" "$wall_s" \
    "$(printf '%s\n' "$measures" | cut -f 1-3)" "$load_start" "$load_end" "$(counts "$e/stdout.txt")" \
    "$(printf '%s\n' "$measures" | cut -f 4)" >>"$records"
  tool stop
  stop_rc=$?
  index=.ccting
  [ "$side" != fork ] || index=.codegraph
  for f in "$r"/state/*.log "$r/repo/$index/errors.log"; do
    [ ! -f "$f" ] || cp "$f" "$e/"
  done
  [ "$stop_rc" -eq 0 ] || { echo "done-4: run $order: the $side stop is unproven" >&2; exit 1; }
  echo "done-4: run $order $side exit $rc wall $wall_s s"
}

if [ "$(uname -s)" != Darwin ]; then
  mkdir -p "$dir" || exit 1
  printf 'not-run\tdone-4 runs on macOS only (MISSION item 10): this machine is %s\n' "$(uname -s)" >"$records"
else
  mkdir -p "$PARITY_WORK" || exit 1
  # Their 2 is a usage error; any other failure is a failed step, never read as this script's 3, 4 or 6.
  for prepare in prepare-fork prepare-corpus; do
    sh "$PARITY_DIR/bin/$prepare.sh"
    case $? in 0) ;; 2) exit 2 ;; *) exit 1 ;; esac
  done
  SIDE=fork
  side_env "$run/run-1"
  require_tool
  SIDE=tessera
  side_env "$run/run-2"
  require_tool
  # Each run sets SIDE and its state dir before it starts, so the exit trap stops the run in hand.
  own_run "$run" clone run-1 run-2 run-3 run-4
  mkdir "$dir" || exit 1
  clone_corpus "$run/clone" || { echo "done-4: cannot clone the corpus into $run/clone" >&2; exit 1; }
  [ ! -e "$run/clone/.codegraph" ] && [ ! -e "$run/clone/.ccting" ] ||
    { echo "done-4: the clone already holds an index" >&2; exit 1; }
  {
    echo "# corpus $CORPUS_COMMIT"
    echo "# fork $FORK_COMMIT"
    echo "# tessera $TESSERA_BIN"
    echo "# settings, both sides: a fresh HOME and state dir per run, NO_COLOR=1 DO_NOT_TRACK=1; fork:" \
      "CODEGRAPH_STATE_DIR CODEGRAPH_TELEMETRY=0 CODEGRAPH_NO_UPDATE_CHECK=1; tessera: CCTING_STATE_DIR" \
      "CCTING_TELEMETRY=0 CCTING_NO_UPDATE_CHECK=1, XDG_CONFIG_HOME under its HOME, whose ccting config.toml sets" \
      "savings_line = false;" \
      "no other CODEGRAPH_*, CCTING_* or TESSERA_* variable, and no CODETEAM_SESSION"
    echo "# telemetry, Do Not Track and the update check off are the fork's one non-default;" \
      "Tessera reads none of them"
    echo "# CPU and peak: fork: user and sys CPU and ru_maxrss of the init tree (/usr/bin/time -l); tessera: user" \
      "and sys CPU of client, server and builder with their reaped children, peak the max lifetime footprint of" \
      "client, server, builder"
  } >"$records" || exit 1
  cold_run 1 fork
  cold_run 2 tessera
  cold_run 3 tessera
  cold_run 4 fork
fi

# The Rust step; rust-step.sh prints its summary line and maps its outcome to this script's exit.
PARITY_DONE_4_RUNS=$records PARITY_DONE_4_VERDICT="$dir/VERDICT-done-4.txt"
export PARITY_DONE_4_RUNS PARITY_DONE_4_VERDICT
sh "$PARITY_DIR/bin/rust-step.sh" done-4 tessera-parity-done-4 "$dir/done-4.log"
rc=$?
case "$rc" in 0|4|6) ;; *) exit 1 ;; esac
[ ! -f "$PARITY_DONE_4_VERDICT" ] || cat "$PARITY_DONE_4_VERDICT"
echo "done-4: verdict in $PARITY_DONE_4_VERDICT"
exit "$rc"
