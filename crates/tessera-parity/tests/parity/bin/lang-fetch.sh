#!/bin/sh
# Checks out each language sample (samples.tsv) under LANG_TEST_DIR at its pinned commit.
#
#   crates/tessera-parity/tests/parity/bin/lang-fetch.sh [language...]        (default: every language)
#
# Creates LANG_TEST_DIR when it is missing: fetching is the one step that may. A sample already at its commit is
# skipped. Each sample is a shallow fetch of the pinned commit and its last LANG_FETCH_DEPTH commits (default 8),
# enough history for the blast and orphans queries (lang-queries.tsv uses HEAD~2). Never touches a folder that
# holds another repo: it stops on it instead. Exit 0 when every named sample is in place, else 1; LANG_TEST_DIR has no
# default, and unset it is a usage error, exit 2.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
. "$PARITY_DIR/bin/lang-lib.sh"
depth=${LANG_FETCH_DEPTH:-8}
[ $# -gt 0 ] || set -- $(sample_languages)
[ -n "${LANG_TEST_DIR:-}" ] || { echo "lang-fetch: LANG_TEST_DIR is not set" >&2; exit 2; }
mkdir -p "$LANG_TEST_DIR" || { echo "lang-fetch: cannot create $LANG_TEST_DIR" >&2; exit 1; }
failed=0
for lang in "$@"; do
  url=$(sample_field "$lang" 2); commit=$(sample_field "$lang" 3)
  [ -n "$url" ] || { echo "lang-fetch: $lang: no row in samples.tsv" >&2; failed=1; continue; }
  dir=$(sample_dir "$url")
  if sample_at "$dir" "$commit"; then echo "lang-fetch: $lang: have $dir at $commit"; continue; fi
  if [ -e "$dir" ] && [ "$(git -C "$dir" remote get-url origin 2>/dev/null)" != "$url" ]; then
    echo "lang-fetch: $lang: $dir exists and is not a clone of $url; not touching it" >&2; failed=1; continue
  fi
  [ -d "$dir/.git" ] || { git init --quiet "$dir" && git -C "$dir" remote add origin "$url"; }
  # Auto maintenance off: a background run holding objects/maintenance.lock breaks a later local clone of $dir.
  if git -C "$dir" -c maintenance.auto=false -c gc.auto=0 fetch --quiet --depth "$depth" origin "$commit" && git -C "$dir" checkout --quiet --detach "$commit"; then
    echo "lang-fetch: $lang: fetched $url at $commit into $dir"
  else
    echo "lang-fetch: $lang: could not fetch $url at $commit" >&2; failed=1
  fi
done
echo "lang-fetch: $(du -sk "$LANG_TEST_DIR" | cut -f1) KB in $LANG_TEST_DIR"
exit "$failed"
