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

printf 'wrapper %s %s\n' "$n" "$hold" >> "$PS_SHIM_DIR/trace.log"
if [ "$hold" = hold ]; then
  export PS_SHIM_INVOCATION=$n
  exec node "$PS_SHIM_DIR/ps_shim.mjs" "$@"
fi
printf 'ps-start %s\n' "$n" >> "$PS_SHIM_DIR/trace.log"
exec /bin/ps "$@"
