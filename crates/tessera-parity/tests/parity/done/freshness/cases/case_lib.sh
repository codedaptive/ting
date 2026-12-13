# Shared by done/freshness/cases/*.sh (sourced, never run), after bin/lib.sh. Each case runs Tessera alone
# (SIDE=tessera) on its own throwaway corpus clone, owns its scenario dir as a scenario does (own_run), and writes its
# answers raw (capture) under <answers-dir>/case/<case>/ beside a facts.tsv for its judge.
# shellcheck shell=sh

# case_start <scenario-dir> <answers-dir> <case> <disposable-names...>: the run's environment, ownership and folders,
# then the clone at $repo; sets $repo and $out (the case's answer folder) and starts facts.tsv empty.
case_start() {
  _cs_dir=$1; _cs_answers=$2; _cs_case=$3; shift 3
  side_env "$_cs_dir"; require_tool; own_run "$_cs_dir" "$@"; make_side_dirs || exit 1
  repo="$_cs_dir/repo"; out="$_cs_answers/case/$_cs_case"
  mkdir -p "$out" || exit 1
  : >"$out/facts.tsv"
  clone_corpus "$repo" || exit 1
}

# fact <key> <value>: one line of the case's facts.tsv.
fact() { printf '%s\t%s\n' "$1" "$2" >>"$out/facts.tsv"; }

# run_pids: the pids of this run's Tessera processes, one per line: those whose command is TESSERA_BIN and whose
# environment holds CCTING_STATE_DIR=$PARITY_STATE, which the adapter gives every child of this run and no other
# run shares (each run has its own state dir). Darwin's `ps -E` appends the environment to the command; the parity
# paths hold no spaces (tool/process_identity.mjs refuses any that do), so a space-bounded match is exact.
run_pids() {
  ps -Eww -axo pid=,command= 2>/dev/null | awk -v bin="$TESSERA_BIN " -v state=" CCTING_STATE_DIR=$PARITY_STATE" '{
    pid = $1; line = $0; sub(/^ *[0-9]+ +/, "", line)
    if (index(line, bin) != 1) next
    at = index(line, state)
    if (at == 0) next
    rest = substr(line, at + length(state), 1)
    if (rest == "" || rest == " ") print pid
  }'
}
