#!/bin/sh
# Test-only Node startup proxy for held lookups; free lookups exec ps without Node. It stands first on the test PATH.
# The first held start writes readiness to $PS_PROXY_READY and stops itself, letting the test kill it after the wrapper
# has logged its hold but before the held script logs Node entry. Later held starts run the real Node at $PS_PROXY_NODE.
if [ -e "$PS_PROXY_READY" ]; then
  exec "$PS_PROXY_NODE" "$@"
fi
: > "$PS_PROXY_READY"
kill -STOP $$
exec "$PS_PROXY_NODE" "$@"
