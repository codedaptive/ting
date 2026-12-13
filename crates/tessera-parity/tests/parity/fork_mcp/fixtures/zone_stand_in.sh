#!/bin/sh
# Compare exposes the selected paths and prints an empty run's summary line (none with FAKE_NO_SUMMARY set, as
# cleanup's stand-in); other targets use cleanup's stand-in.
case "$1" in
  harness_compare*)
    echo "left $PARITY_LEFT"
    echo "right $PARITY_RIGHT"
    [ -n "${FAKE_NO_SUMMARY:-}" ] ||
      echo "parity: 0 left, 0 right, 0 differences, 0 known, 0 skipped, 0 unresolved, 0 better, 0 reported" ;;
  *) exec sh "$0.cleanup" "$@" ;;
esac
