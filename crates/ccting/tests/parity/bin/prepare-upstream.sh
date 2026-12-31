#!/bin/sh
set -eu
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
dest="$PARITY_WORK/upstream"
lock="$PARITY_DIR/upstream/package-lock.json"
locked=$(node -p 'require(require("path").resolve(process.argv[1])).packages["node_modules/@colbymchenry/codegraph"].version' "$lock" 2>/dev/null) || locked="unreadable"
if [ "$locked" != "$UPSTREAM_VERSION" ]; then
  echo "prepare-upstream: UPSTREAM_VERSION is $UPSTREAM_VERSION but $lock pins $locked; upstream installs only the locked version" >&2
  exit 1
fi
if [ "$(cat "$dest/.parity-installed" 2>/dev/null)" = "$UPSTREAM_VERSION" ] && cmp -s "$dest/package-lock.json" "$lock"; then
  echo "prepare-upstream: upstream $UPSTREAM_VERSION already installed at $dest"
  exit 0
fi
mkdir -p "$dest"
cp "$PARITY_DIR/upstream/package.json" "$lock" "$dest/"
log="$PARITY_WORK/upstream-install.log"
npm ci --prefix "$dest" --cache "$PARITY_WORK/npm-cache" --ignore-scripts --no-audit --no-fund >"$log" 2>&1 || {
  echo "prepare-upstream: the install failed; last lines of $log:" >&2
  tail -20 "$log" >&2
  exit 1
}
pkg="$dest/node_modules/@colbymchenry/codegraph"
got=$(node -p 'require(require("path").resolve(process.argv[1])).version' "$pkg/package.json" 2>/dev/null) || got="unreadable"
[ "$got" = "$UPSTREAM_VERSION" ] || { echo "prepare-upstream: $pkg/package.json has version $got, not $UPSTREAM_VERSION" >&2; exit 1; }
[ -f "$pkg/npm-shim.js" ] || { echo "prepare-upstream: $pkg/npm-shim.js is missing" >&2; exit 1; }
echo "$UPSTREAM_VERSION" >"$dest/.parity-installed"
echo "prepare-upstream: installed @colbymchenry/codegraph@$UPSTREAM_VERSION ($UPSTREAM_COMMIT) at $dest"
