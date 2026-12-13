#!/bin/sh
# Copies paths of the judged commit's tree out of git, so a Done check reads the source and docs of the build it
# judges, never the harness's own checkout.
#
#   sh crates/tessera-parity/tests/parity/bin/judged-tree.sh <dest> <path>...
#
# The repository is the checkout holding this script. The judged commit is the parenthesised last token of the first
# line of `$TESSERA_BIN version` (`<version> (<commit>)`); when TESSERA_BIN is unset, its version fails, or the token
# is missing or `unknown`, it is TESSERA_BUILD_COMMIT. Every check is made before anything is: no commit, `unknown`, a
# commit not in the repository, a <path> absent at that commit, an existing <dest>, or no <path> is a usage error.
# Then <dest> is made and `git archive <commit> <path>...` is extracted into it, so <dest>/<path> holds each path as
# committed. On success the commit's full id is printed on stdout.
#
# Environment: TESSERA_BIN (optional), the binary whose version names the commit; TESSERA_BUILD_COMMIT (optional), the
# commit when the version names none.
#
# Exit codes: 0 the tree is in <dest>; 1 the archive or its extraction failed; 2 a usage error (one line on stderr
# naming why; nothing is made).
set -u
[ $# -ge 2 ] || { echo 'usage: bin/judged-tree.sh <dest> <path>...' >&2; exit 2; }
dest=$1
shift
# Absolute, since git writes the archive from the repository.
case "$dest" in /*) ;; *) dest="$PWD/$dest" ;; esac
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
refuse() { echo "judged-tree: $*" >&2; exit 2; }

commit=""
# Without CODETEAM_SESSION or CCTING_TOKENS_SAVED, either of which would turn Ting's tokens-saved line on (server spec
# rule 27), so the version line is Ting's alone.
if [ -n "${TESSERA_BIN:-}" ] &&
  version=$(env -u CODETEAM_SESSION -u CCTING_TOKENS_SAVED "$TESSERA_BIN" version 2>/dev/null); then
  last=$(printf '%s\n' "$version" | head -1 | awk '{ print $NF }')
  case "$last" in "("*")") commit=${last#(}; commit=${commit%)} ;; esac
fi
[ -n "$commit" ] && [ "$commit" != unknown ] || commit=${TESSERA_BUILD_COMMIT:-}
[ -n "$commit" ] && [ "$commit" != unknown ] ||
  refuse "no judged commit: TESSERA_BIN's version names none and TESSERA_BUILD_COMMIT is ${commit:-unset}"
full=$(git -C "$REPO_ROOT" rev-parse --verify -q "$commit^{commit}") || refuse "commit $commit is not in $REPO_ROOT"
for p in "$@"; do
  git -C "$REPO_ROOT" cat-file -e "$full:$p" 2>/dev/null || refuse "$p is absent at commit $full"
done
[ ! -e "$dest" ] || refuse "$dest exists"

tar="$dest/.judged-tree.tar"
mkdir -p "$dest" && git -C "$REPO_ROOT" archive -o "$tar" "$full" "$@" && tar -xf "$tar" -C "$dest" && rm -f "$tar" ||
  { echo "judged-tree: cannot copy commit $full's $* into $dest" >&2; exit 1; }
echo "$full"
