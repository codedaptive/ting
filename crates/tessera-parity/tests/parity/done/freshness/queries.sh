#!/bin/sh
# The answer side of Done 15 (SPEC-ting-server rules 52 and 53), Tessera only: a throwaway corpus clone,
# indexed and left alone, so every answer is read from one settled state; every row of queries.tsv is asked as
# bin/run-harness.sh asks it (tool query, its routes), then the JSON form of each CLI command queries.tsv asks only
# in text, the CLI's grep with hits and with none, and two guidance answers (a symbol the corpus does not hold), text
# and JSON.
#
#   done/freshness/queries.sh <scenario-dir> <answers-dir>      (bin/done-15.sh runs it)
#
# Writes, raw (lib.sh's capture form): <answers-dir>/<tool>/<id>.txt for each asked row, the extra rows as
# <tool>/json-<id>.txt, grep/cli-<id>.txt and callers/guidance-missing[-json].txt; <answers-dir>/skipped.tsv
# (<tool> TAB <id> TAB <reason>)
# for a row the adapter skips; <answers-dir>/facts.tsv with `head` TAB <the clone's HEAD>, the revision every answer
# here must name. The scenario dir is owned like a scenario's (own_run); its repo, state and home go when it ends.
# Exit codes: 0 asked; 1 the clone or its index failed; the adapter's code when Tessera is not built.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/../.." && pwd)
SIDE=tessera; dir=$1; answers=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" repo; make_side_dirs || exit 1
repo="$dir/repo"
clone_corpus "$repo" || exit 1
mkdir -p "$answers" || exit 1
capture "$dir/index.txt" tool index "$repo" || { echo "done-15: index failed: $dir/index.txt" >&2; exit 1; }
printf 'head\t%s\n' "$(git -C "$repo" rev-parse HEAD)" >"$answers/facts.tsv"
: >"$answers/skipped.tsv"

grep -v '^#' "$PARITY_DIR/queries.tsv" | while IFS= read -r line; do
  [ -n "$line" ] || continue
  # Split on tabs into the positional parameters: <tool> <id> <args...>.
  old_ifs=$IFS; IFS='	'; set -f; set -- $line; set +f; IFS=$old_ifs
  t=$1; id=$2; shift 2
  capture "$answers/$t/$id.txt" tool query "$repo" "$t" "$@"
  if [ $? = 4 ]; then
    printf '%s\t%s\t%s\n' "$t" "$id" "$(tail -2 "$answers/$t/$id.txt" | head -1)" >>"$answers/skipped.tsv"
    rm -f "$answers/$t/$id.txt"
  fi
done

# The JSON forms queries.tsv lacks: each CLI command that takes one, on the same arguments as its text row.
mod=apps/mootx01/rust/src/commands/mod.rs
capture "$answers/callees/json-dispatch.txt" tool cli "$repo" callees dispatch -f "$mod" -j
capture "$answers/context/json-outbox-insert.txt" tool cli "$repo" context how does the outbox store insert entries -f json
capture "$answers/affected/json-outbox-store-depth1.txt" tool cli "$repo" affected \
  packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift -d 1 -j
capture "$answers/implementations/json-embedding-provider.txt" tool cli "$repo" implementations EmbeddingProvider -j
capture "$answers/cycles/json-repo.txt" tool cli "$repo" cycles -j
# The CLI's grep, which queries.tsv asks only through MCP: with hits, and with none (its note, Stale and Index lines
# on stderr, stdout empty).
capture "$answers/grep/cli-codex-memory-store.txt" tool cli "$repo" grep CodexMemoryStore --in apps/mootx01
capture "$answers/grep/cli-zero-hits.txt" tool cli "$repo" grep parityNoSuchText
# Guidance after reading the index: callers of a name the corpus does not hold.
capture "$answers/callers/guidance-missing.txt" tool query "$repo" callers parityNoSuchSymbol
capture "$answers/callers/guidance-missing-json.txt" tool query "$repo" callers parityNoSuchSymbol -j
exit 0
