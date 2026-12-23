#!/bin/sh
set -eu
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
usage='usage: prepare-corpus.sh [moot|ting]'
[ "$#" -le 1 ] || { echo "$usage" >&2; exit 2; }
case "${1-moot}" in
  moot)
    dest="$PARITY_WORK/corpus"; commit=$CORPUS_COMMIT; url=$CORPUS_URL
    source_var=CORPUS_SOURCE; source_path=${CORPUS_SOURCE:-} ;;
  ting)
    dest="$PARITY_WORK/corpus-ting"; commit=$TING_CORPUS_COMMIT; url=$TING_CORPUS_URL
    source_var=TING_CORPUS_SOURCE; source_path=${TING_CORPUS_SOURCE:-} ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
mkdir -p "$PARITY_WORK"
if git -C "$dest" cat-file -e "$commit^{commit}" 2>/dev/null; then
  echo "prepare-corpus: $dest holds $commit"
  exit 0
fi
[ -n "$source_path" ] || { echo "prepare-corpus: $source_var is not set" >&2; exit 2; }
if [ ! -d "$dest/.git" ]; then
  if git -C "$source_path" cat-file -e "$commit^{commit}" 2>/dev/null; then
    git clone --quiet --no-checkout "$source_path" "$dest"
  else
    git clone --quiet --no-checkout "$url" "$dest"
  fi
fi
git -C "$dest" cat-file -e "$commit^{commit}" 2>/dev/null || git -C "$dest" -c maintenance.auto=false -c gc.auto=0 fetch --quiet origin "$commit"
git -C "$dest" cat-file -e "$commit^{commit}" || { echo "prepare-corpus: $commit not found" >&2; exit 1; }
echo "prepare-corpus: $dest holds $commit"
