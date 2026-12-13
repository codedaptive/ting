# Shared by bin/lang-fetch.sh and bin/lang-harness.sh (sourced, never run). Needs PARITY_DIR and harness.conf;
# run_language and place_golden also need bin/lib.sh (tool, capture, side_env, own_run, make_side_dirs), SIDE and
# mode (fork, fork-mcp or tessera); place_golden also needs max_kb.
# shellcheck shell=sh

# sample_languages: every language in samples.tsv, in file order.
sample_languages() { grep -v '^#' "$PARITY_DIR/samples.tsv" | cut -f1; }

# sample_field <language> <n> / symbol_field <language> <n>: field n of the language's row in samples.tsv
# (2 url, 3 commit) or lang-symbols.tsv (2 indexed_as, 3 type, 4 func, 5 file, 6 dir); nothing when it has no row.
sample_field() { grep -v '^#' "$PARITY_DIR/samples.tsv" | awk -F '\t' -v l="$1" -v n="$2" '$1 == l { print $n; exit }'; }
symbol_field() { grep -v '^#' "$PARITY_DIR/lang-symbols.tsv" | awk -F '\t' -v l="$1" -v n="$2" '$1 == l { print $n; exit }'; }

# sample_dir <url>: the sample's checkout, LANG_TEST_DIR/<owner>__<repo>. Rows naming one URL share it.
sample_dir() {
  _r=${1%.git}; _repo=${_r##*/}; _r=${_r%/*}; _owner=${_r##*/}
  echo "$LANG_TEST_DIR/${_owner}__${_repo}"
}

# sample_at <dir> <commit>: the checkout at <dir> is at <commit> (a full sha).
sample_at() { [ "$(git -C "$1" rev-parse --verify --quiet HEAD 2>/dev/null)" = "$2" ]; }

# lang_queries <language>: the language's queries, tab-separated <tool> <id> <args...>: every `*` row of
# lang-queries.tsv and the language's own rows, with {TYPE}, {FUNC}, {FILE} and {DIR} filled from lang-symbols.tsv
# (literal replacement: a value may hold any character but a tab).
lang_queries() {
  grep -v '^#' "$PARITY_DIR/lang-queries.tsv" | awk -F '\t' -v OFS='\t' -v l="$1" \
    -v t="$(symbol_field "$1" 3)" -v f="$(symbol_field "$1" 4)" -v p="$(symbol_field "$1" 5)" -v d="$(symbol_field "$1" 6)" '
    function fill(s, key, val,   i, out) {
      out = ""
      while ((i = index(s, key)) > 0) { out = out substr(s, 1, i - 1) val; s = substr(s, i + length(key)) }
      return out s
    }
    $1 == "*" || $1 == l {
      line = ""
      for (n = 2; n <= NF; n++) {
        v = fill(fill(fill(fill($n, "{TYPE}", t), "{FUNC}", f), "{FILE}", p), "{DIR}", d)
        line = (n == 2) ? v : line OFS v
      }
      print line
    }'
}

# run_language <language> <run-dir> <sample> <commit>: clones the sample into <run-dir>/repo, builds its index and
# answers every query into <run-dir>/raw through the mode's verb (fork and tessera `query`, fork-mcp `mcp-query`),
# then writes the run's substitutions, <run-dir>/subst.tsv. fork's index answer is raw/index/build.txt; fork-mcp's
# (a CLI index, not an MCP tool) is <run-dir>/index-build.txt and tessera's (its index step, `init -y`)
# <run-dir>/cold-build.txt, both outside raw/ with an index row in skipped.tsv. A query the adapter skips (exit 4)
# leaves no answer file and a row in <run-dir>/answers/skipped.tsv (skip_answer). Fails (and writes no query
# answers) when the clone or index build fails. A subshell owns cleanup even on early exit; its stop failure
# reaches the language harness independently of the answer judge.
run_language() (
  _run=$2; side_env "$_run"; own_run "$_run" repo; make_side_dirs || exit 1
  mkdir "$_run/repo" && git clone --quiet --no-checkout "$3" "$_run/repo" &&
    git -C "$_run/repo" checkout --quiet --detach "$4" || exit 1
  _verb=query
  case "$mode" in
    fork) capture "$_run/raw/index/build.txt" tool index "$_run/repo" || exit 1 ;;
    fork-mcp)
      _verb=mcp-query
      capture "$_run/index-build.txt" tool index "$_run/repo" || exit 1
      add_skip "$_run" index build 'CLI index, not an MCP tool' ;;
    tessera)
      capture "$_run/cold-build.txt" tool index "$_run/repo" || exit 1
      add_skip "$_run" index build 'init -y index step, not an MCP tool' ;;
  esac
  lang_queries "$1" | while IFS= read -r line; do
    old_ifs=$IFS; IFS='	'; set -f; set -- $line; set +f; IFS=$old_ifs
    t=$1; id=$2; shift 2
    capture "$_run/raw/$t/$id.txt" tool "$_verb" "$_run/repo" "$t" "$@"
    [ $? != 4 ] || skip_answer "$_run" "$t" "$id"
  done
  : >"$_run/subst.tsv"
  for pair in "RUN:$_run" "WORK:$PARITY_WORK" "FORK:$PARITY_WORK/fork" "HOME:$HOME"; do
    token="<${pair%%:*}>"; dir=${pair#*:}
    phys=$(cd "$dir" 2>/dev/null && pwd -P) || phys=$dir
    printf '%s\t%s\n%s\t%s\n%s\t%s\n' "$token" "$dir" "$token" "$phys" "$token" "/System/Volumes/Data$phys" >>"$_run/subst.tsv"
  done
)

# skip_answer <run-dir> <tool> <id>: turns a skipped query's answer into a skipped.tsv row. capture ends the answer
# with the exit marker, so the line before it is the adapter's last stderr line, `<side>: skipped: <reason>`.
skip_answer() {
  _answer="$1/raw/$2/$3.txt"
  _reason=$(tail -2 "$_answer" | head -1)
  _reason=${_reason#fork: skipped: }; _reason=${_reason#tessera: skipped: }
  rm -f "$_answer"
  add_skip "$1" "$2" "$3" "$_reason"
}

# add_skip <run-dir> <tool> <id> <reason>: one row of <run-dir>/answers/skipped.tsv, which its first row creates
# with the header `# tool<TAB>query<TAB>reason`; a run with no row has no skipped.tsv. It is written before the Rust
# step, which normalises only the .txt answers into the same folder and reads the file there.
add_skip() {
  _skips="$1/answers/skipped.tsv"
  [ -f "$_skips" ] || { mkdir -p "$1/answers" && printf '# tool\tquery\treason\n' >"$_skips"; }
  printf '%s\t%s\t%s\n' "$2" "$3" "$4" >>"$_skips"
}

# golden_hash <dir>: one sha256 over every answer file under <dir> and its skipped.tsv when it has one (each path and
# its bytes), in a fixed order. A folder without skipped.tsv lists exactly its answer files, so it hashes as the
# answer files alone do.
golden_hash() {
  (cd "$1" && find . \( -name '*.txt' -o -path ./skipped.tsv \) | LC_ALL=C sort | xargs shasum -a 256) |
    shasum -a 256 | cut -c1-64
}

# golden_for <language>: Tessera's left set for the language, the fork's MCP goldens at
# LANG_TEST_DIR/golden-mcp/<language>, when their hash matches golden/lang/outside-mcp.tsv. The CLI goldens
# (golden/lang/) are never Tessera's left set. Fails, saying why on stderr, otherwise.
golden_for() {
  _dir="$LANG_TEST_DIR/golden-mcp/$1"
  _want=$(awk -F '\t' -v l="$1" '$1 == l { print $2 }' "$PARITY_DIR/golden/lang/outside-mcp.tsv" 2>/dev/null)
  if [ -n "$_want" ] && [ -d "$_dir" ] && [ "$(golden_hash "$_dir")" = "$_want" ]; then echo "$_dir"; return 0; fi
  echo "lang-harness: $1: no fork MCP golden (at $_dir with its hash in golden/lang/outside-mcp.tsv)" >&2
  return 1
}

# place_golden <language> <answers-dir>: copies a fork run's normalised answers, with its skipped.tsv when there is
# one, to where the language's golden lives (lang-harness.sh's header gives the rule), first removing the answer
# files and skipped.tsv of every place the mode uses, and keeps the mode's list of goldens outside the repo in step
# (language, sha256, KB; sorted): golden/lang/outside.tsv for fork, golden/lang/outside-mcp.tsv for fork-mcp. A run
# that left no answers places nothing and keeps the language's old golden.
place_golden() {
  [ -n "$(find "$2" -name '*.txt' 2>/dev/null | head -1)" ] || { echo "  golden $1: no answers in $2; old golden kept" >&2; return 1; }
  _bytes=$(find "$2" -name '*.txt' -exec cat {} + | wc -c | tr -d ' ')
  _out="$LANG_TEST_DIR/golden/$1"; _list="$PARITY_DIR/golden/lang/outside.tsv"; _dest=$_out
  if [ "$mode" = fork-mcp ]; then
    _out="$LANG_TEST_DIR/golden-mcp/$1"; _list="$PARITY_DIR/golden/lang/outside-mcp.tsv"; _dest=$_out
  else
    _in="$PARITY_DIR/golden/lang/$1"; clear_golden "$_in"
    [ "$_bytes" -gt $((max_kb * 1024)) ] || [ -n "$(find "$2" -name '*.txt' -size +256k | head -1)" ] || _dest=$_in
  fi
  clear_golden "$_out"
  touch "$_list"; awk -F '\t' -v l="$1" '$1 != l' "$_list" >"$_list.new" && mv "$_list.new" "$_list"
  mkdir -p "$_dest" && cp -R "$2/." "$_dest/"
  if [ "$_dest" = "$_out" ]; then
    printf '%s\t%s\t%s\n' "$1" "$(golden_hash "$_dest")" "$((_bytes / 1024))" >>"$_list"
    LC_ALL=C sort -o "$_list" "$_list"
  fi
  echo "  golden $1: $((_bytes / 1024)) KB in $_dest"
}

# clear_golden <dir>: removes a golden folder's answer files and its skipped.tsv, when the folder exists.
clear_golden() {
  [ -d "$1" ] || return 0
  find "$1" -name '*.txt' -delete
  rm -f "$1/skipped.tsv"
}
