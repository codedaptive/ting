#!/bin/sh
# Builds the fork's CLI at FORK_COMMIT in PARITY_WORK/fork: a clone of FORK_SOURCE (never built or edited in
# place), then npm ci, npm run build and the native kernel (scripts/build-kernel.sh, which needs a Rust toolchain),
# so the fork extracts with the kernel as Tessera does. A finished build leaves PARITY_WORK/fork/.parity-built
# holding the commit; a second call with the same commit does nothing. The build log is PARITY_WORK/fork-build.log.
# FORK_SOURCE has no default: a build with it unset is a usage error, exit 2.
# A cargo wrapper may redirect CARGO_TARGET_DIR, but build-kernel.sh needs the fork-local target to find its
# kernel build; set it only in the build subshell so callers need not export it themselves.
# PARITY_WORK may sit under a Cargo workspace (the default, <checkout>/target/parity-work, does), and cargo then
# refuses to build the clone's kernel as a member it does not list. So after the checkout the clone's
# codegraph-kernel/Cargo.toml gets a `[workspace]` line when it has none, making the kernel its own workspace. In an
# existing clone that file is first restored to its committed content, so the edit never blocks the next checkout.
set -eu
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
dest="$PARITY_WORK/fork"
mkdir -p "$PARITY_WORK"
if [ "$(cat "$dest/.parity-built" 2>/dev/null)" = "$FORK_COMMIT" ]; then
  echo "prepare-fork: fork $FORK_COMMIT already built at $dest"
  exit 0
fi
[ -n "${FORK_SOURCE:-}" ] || { echo "prepare-fork: FORK_SOURCE is not set" >&2; exit 2; }
kernel_toml=codegraph-kernel/Cargo.toml
if [ -d "$dest/.git" ]; then
  if git -C "$dest" ls-files --error-unmatch -- "$kernel_toml" >/dev/null 2>&1; then
    git -C "$dest" checkout --quiet -- "$kernel_toml"
  fi
else
  git clone --quiet --no-checkout "$FORK_SOURCE" "$dest"
fi
git -C "$dest" checkout --quiet --detach "$FORK_COMMIT"
if [ -f "$dest/$kernel_toml" ] && ! grep -qx '\[workspace\]' "$dest/$kernel_toml"; then
  [ -z "$(tail -c 1 "$dest/$kernel_toml")" ] || echo >>"$dest/$kernel_toml"
  echo '[workspace]' >>"$dest/$kernel_toml"
fi
echo "prepare-fork: building fork $FORK_COMMIT in $dest (log: $PARITY_WORK/fork-build.log)"
( export CARGO_TARGET_DIR="$dest/codegraph-kernel/target"; cd "$dest" && npm ci && npm run build && bash scripts/build-kernel.sh ) >"$PARITY_WORK/fork-build.log" 2>&1 || {
  echo "prepare-fork: the build failed; last lines of $PARITY_WORK/fork-build.log:" >&2
  tail -20 "$PARITY_WORK/fork-build.log" >&2
  exit 1
}
echo "$FORK_COMMIT" >"$dest/.parity-built"
