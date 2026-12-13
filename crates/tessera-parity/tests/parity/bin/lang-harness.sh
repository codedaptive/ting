#!/bin/sh
# The language-sample run (crates/tessera-parity/tests/parity/README.md, "Language samples"): the query set of lang-queries.tsv against
# each language's sample (samples.tsv), through the same adapter, normaliser and comparer as bin/run-harness.sh.
#
#   crates/tessera-parity/tests/parity/bin/lang-harness.sh [fork|tessera] [--mcp] [--fetch] [language...]
#                                                    (default: fork through its CLI, every language)
#
# --fetch first runs bin/lang-fetch.sh for the named languages (the one step that may create LANG_TEST_DIR).
# Three modes, each with its run root PARITY_WORK/runs/lang-<mode>:
#   fork        the fork's CLI (`query`). Writes each language's goldens: golden/lang/<language>/ when the set is at
#               most LANG_GOLDEN_MAX_KB (48) KB and no answer is over 256 KB, else LANG_TEST_DIR/golden/<language>/
#               with its hash in golden/lang/outside.tsv.
#   fork --mcp  mode fork-mcp: the fork through MCP (`mcp-query`). Writes each language's goldens, with its
#               skipped.tsv, to LANG_TEST_DIR/golden-mcp/<language>/ with the hash in golden/lang/outside-mcp.tsv.
#   tessera     Tessera through its adapter (`query`: MCP, and Tessera's CLI for the `-j` rows it answers that
#               way; tessera --mcp is a usage error, exit 2). Its left set is LANG_TEST_DIR/golden-mcp/<language> when the hash matches, else the language is
#               no-golden. It writes no goldens. Every Tessera language run is judged and recorded, so TESSERA_BIN
#               must be a release build (require_release_bin, bin/lib.sh): else exit 3 before anything is made.
# A query the adapter skips (exit 4) leaves no answer and a row in the language's answers/skipped.tsv; fork-mcp and
# tessera also list their index step there (its answer stays outside raw/).
# LANG_TEST_DIR has no default: unset, it is a usage error, exit 2. A missing sample, or every sample when the
# LANG_TEST_DIR folder is absent, is SKIPPED, never passed.
# Prints one line per language and the summary
# "lang-samples: <p> passed, <f> failed, <s> skipped". Exits non-zero when any language failed; 6 when every
# language was skipped (none passed or failed) and the Rust step passed; otherwise 0 when the run passed or some
# languages were skipped, or the code of the step that stopped the run.
#
# Steps per language: clone the sample from LANG_TEST_DIR into PARITY_WORK/runs/lang-<mode>/<lang>/repo,
# build its index, answer every query, stop the tool. Then one Rust step (harness_lang, through
# `ccjin run --live tessera-parity-lang`, which records it as a receipt under validation/jin/) normalises, judges,
# checks correct/<language>.tsv and compares.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
SIDE=fork; mcp=0; fetch=0; langs=""
usage='usage: bin/lang-harness.sh [fork|tessera] [--mcp] [--fetch] [language...]'
for a in "$@"; do
  case "$a" in
    fork|tessera) SIDE=$a ;;
    --mcp) mcp=1 ;;
    --fetch) fetch=1 ;;
    -*) echo "$usage" >&2; exit 2 ;;
    *) langs="$langs $a" ;;
  esac
done
if [ "$mcp" = 1 ] && [ "$SIDE" != fork ]; then echo "$usage" >&2; exit 2; fi
mode=$SIDE
[ "$mcp" = 0 ] || mode=fork-mcp
. "$PARITY_DIR/bin/lib.sh"
if [ "$SIDE" = tessera ]; then require_release_bin lang-harness || exit $?; fi
[ -n "${LANG_TEST_DIR:-}" ] || { echo "lang-harness: LANG_TEST_DIR is not set" >&2; exit 2; }
. "$PARITY_DIR/bin/lang-lib.sh"
max_kb=${LANG_GOLDEN_MAX_KB:-48}
[ -n "$langs" ] || langs=$(sample_languages)
for l in $langs; do
  [ -n "$(sample_field "$l" 2)" ] && [ -n "$(symbol_field "$l" 2)" ] || { echo "lang-harness: no sample or symbols for '$l'" >&2; exit 2; }
done
[ "$fetch" = 0 ] || sh "$PARITY_DIR/bin/lang-fetch.sh" $langs || echo "lang-harness: some samples could not be fetched; they are skipped" >&2
[ -d "$LANG_TEST_DIR" ] || echo "lang-harness: LANG_TEST_DIR $LANG_TEST_DIR does not exist; every language is skipped"

mkdir -p "$PARITY_WORK"
root="$PARITY_WORK/runs/lang-$mode"
if [ "$SIDE" = fork ]; then sh "$PARITY_DIR/bin/prepare-fork.sh" || exit $?; fi
side_env "$root"
tool version >/dev/null || { rc=$?; echo "lang-harness: $SIDE: not built (adapter exit $rc); nothing written" >&2; exit "$rc"; }
node "$PARITY_DIR/bin/owned_paths.mjs" create "$root" >/dev/null || exit 2

failed=0
outcomes="$root/outcomes.tsv"; : >"$outcomes"
for lang in $langs; do
  url=$(sample_field "$lang" 2); commit=$(sample_field "$lang" 3); sample=$(sample_dir "$url")
  run="$root/$lang"; left=-; state=answered
  if [ "$SIDE" = tessera ]; then left=$(golden_for "$lang") || { left=-; state=no-golden; }; fi
  if [ ! -d "$LANG_TEST_DIR" ]; then state=no-location
  elif ! sample_at "$sample" "$commit"; then state=no-sample
  elif [ "$state" = answered ]; then
    run_language "$lang" "$run" "$sample" "$commit" || { state=index-failed; failed=1; }
  fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$lang" "$state" "$(symbol_field "$lang" 2)" \
    "$run/raw" "$run/answers" "$run/subst.tsv" "$left" >>"$outcomes"
  echo "  $lang: $state"
done

(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_OUTCOMES="$outcomes" PARITY_SIDE="$SIDE" \
  ccjin run --live tessera-parity-lang) >"$root/lang.log" 2>&1
rc=$?
grep -E '^(lang |lang-samples:|  [a-z])' "$root/lang.log"
grep -q '^lang-samples:' "$root/lang.log" || { echo "lang-harness: the Rust step did not run; see $root/lang.log" >&2; tail -20 "$root/lang.log" >&2; exit 1; }
if [ "$SIDE" = fork ]; then
  awk -F '\t' '$2 == "answered" { print $1 }' "$outcomes" | while read -r lang; do place_golden "$lang" "$root/$lang/answers"; done
fi
[ "$failed" = 0 ] || rc=1
# Skipped is never passed: a run with nothing passed or failed exits 6, distinct from every code this script and its tools return (1-4, 129/130/143) and from ccjin's (1-5 and 7; its 6, unproven, never follows a run of a fresh check).
if [ "$rc" = 0 ] && grep -qE '^lang-samples: 0 passed, 0 failed, [1-9][0-9]* skipped' "$root/lang.log"; then rc=6; fi
exit "$rc"
