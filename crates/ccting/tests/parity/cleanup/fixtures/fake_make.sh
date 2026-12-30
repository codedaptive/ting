#!/bin/sh
step=
if [ "${1:-}" = zone-test-one ]; then
  for arg do
    case "$arg" in
      CARGO_TEST_ARGS=*)
        path=${arg#CARGO_TEST_ARGS=}
        path=${path%% *}
        step=${path##*::}
        break ;;
    esac
  done
fi
[ -n "$step" ] || { echo "fake make: unexpected call: $*" >&2; exit 2; }
printf '%s\n' "$*" >>make.log
case "$step" in
  harness_done_*) step=harness_done-${step#harness_done_} ;;
esac
sh zone-stand-in.sh "$step" || exit 2
