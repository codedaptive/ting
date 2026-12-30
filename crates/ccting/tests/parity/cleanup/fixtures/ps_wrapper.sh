#!/bin/sh
# Reserve before Node or ps startup: a killed start must not make a later lookup select the first hold again.
set -eu
n=1
# Builtin checks cheaply skip occupied slots, not grant ownership; mkdir is the atomic commit point.
while :; do
  while [ -d "$PS_SHIM_DIR/invocation-$n" ]; do n=$((n + 1)); done
  /bin/mkdir "$PS_SHIM_DIR/invocation-$n" 2>/dev/null && break
  [ -d "$PS_SHIM_DIR/invocation-$n" ] || exit 1
done
hold=free
case "$PS_SHIM_MODE" in
  transient) [ "$n" -ne 1 ] || hold=hold ;;
  persistent) hold=hold ;;
esac

pid=
previous=
lstart=no
for arg in "$@"; do
  [ "$previous" != -p ] || pid=$arg
  [ "$arg" != lstart= ] || lstart=yes
  previous=$arg
done
target=$pid
if [ "$PS_SHIM_MODE" = swap ] && [ "$pid" = "$PS_SHIM_SWAP_FROM" ]; then
  seen=1
  while :; do
    while [ -d "$PS_SHIM_DIR/swap-$seen" ]; do seen=$((seen + 1)); done
    [ "$lstart" = yes ] || break
    /bin/mkdir "$PS_SHIM_DIR/swap-$seen" 2>/dev/null && break
    [ -d "$PS_SHIM_DIR/swap-$seen" ] || exit 1
  done
  if [ "$lstart" = yes ]; then
    [ "$seen" -ne 2 ] || hold=hold
  fi
  # The held second observation counts even if killed before Node; the fresh attempt sees the changed identity.
  [ "$seen" -lt 3 ] || target=$PS_SHIM_SWAP_TO
fi
printf 'wrapper %s %s\n' "$n" "$hold" >> "$PS_SHIM_DIR/trace.log"
if [ "$hold" = hold ]; then
  export PS_SHIM_INVOCATION=$n PS_SHIM_TARGET=$target
  exec node "$PS_SHIM_DIR/ps_shim.mjs" "$@"
fi
# Rotate the original arguments once, preserving their boundaries while substituting the swapped pid.
if [ "$target" != "$pid" ]; then
  previous=
  for arg in "$@"; do
    shift
    if [ "$previous" = -p ]; then
      set -- "$@" "$target"
    else
      set -- "$@" "$arg"
    fi
    previous=$arg
  done
fi
printf 'ps-start %s\n' "$n" >> "$PS_SHIM_DIR/trace.log"
exec /bin/ps "$@"
