#!/bin/sh
set -eu
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
usage='usage: prepare-corpus.sh [moot|ting|large]'
[ "$#" -le 1 ] || { echo "$usage" >&2; exit 2; }
isolate=; url_alone=
case "${1-moot}" in
  moot)
    dest="$PARITY_WORK/corpus"; commit=$CORPUS_COMMIT; url=$CORPUS_URL
    source_var=CORPUS_SOURCE; source_path=${CORPUS_SOURCE:-} ;;
  ting)
    dest="$PARITY_WORK/corpus-ting"; commit=$TING_CORPUS_COMMIT; url=$TING_CORPUS_URL
    source_var=TING_CORPUS_SOURCE; source_path=${TING_CORPUS_SOURCE:-} ;;
  large)
    dest="$PARITY_WORK/corpus-large"; commit=$LARGE_CORPUS_COMMIT; url=$LARGE_CORPUS_URL
    source_var=LARGE_CORPUS_SOURCE; source_path=${LARGE_CORPUS_SOURCE:-}; isolate=--no-hardlinks; url_alone=yes
    [ -n "$commit" ] || { echo "prepare-corpus: LARGE_CORPUS_COMMIT is empty" >&2; exit 2; } ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
mkdir -p "$PARITY_WORK"
if git -C "$dest" cat-file -e "$commit^{commit}" 2>/dev/null; then
  echo "prepare-corpus: $dest holds $commit"
  exit 0
fi
if [ -z "$source_path" ] && { [ -z "$url_alone" ] || [ -z "$url" ]; }; then
  if [ -n "$url_alone" ]; then
    echo "prepare-corpus: $source_var is not set and LARGE_CORPUS_URL is empty" >&2
  else
    echo "prepare-corpus: $source_var is not set" >&2
  fi
  exit 2
fi
if [ ! -d "$dest/.git" ]; then
  if [ -n "$source_path" ] && git -C "$source_path" cat-file -e "$commit^{commit}" 2>/dev/null; then
    git clone --quiet --no-checkout ${isolate:+"$isolate"} "$source_path" "$dest"
  else
    [ -n "$url" ] || { echo "prepare-corpus: $source_var lacks $commit and LARGE_CORPUS_URL is empty" >&2; exit 1; }
    git clone --quiet --no-checkout ${isolate:+"$isolate"} "$url" "$dest"
  fi
fi
git -C "$dest" cat-file -e "$commit^{commit}" 2>/dev/null || git -C "$dest" -c maintenance.auto=false -c gc.auto=0 fetch --quiet origin "$commit"
git -C "$dest" cat-file -e "$commit^{commit}" || { echo "prepare-corpus: $commit not found" >&2; exit 1; }
echo "prepare-corpus: $dest holds $commit"
