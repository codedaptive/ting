#!/bin/sh
# Stand-in for ccjin, first on the sandbox's PATH: the drive scripts start their Rust step as
# `ccjin run --live tessera-parity-<step>` from the repo root, and the real ccjin would fail in a sandbox that is not a
# repository. It logs each call to ./ccjin.log and runs the sandbox's zone-stand-in.sh with harness_<step>. Like
# `ccjin run --live`, the run's output goes to stderr (stdout is kept for ccjin's report), and the exit is 1 when the
# check failed. Any other call is refused with exit 2.
step=
if [ "$#" -eq 3 ] && [ "$1" = run ] && [ "$2" = --live ]; then
  case "$3" in
    tessera-parity-normalise | tessera-parity-compare | tessera-parity-scenarios | tessera-parity-lang | \
      tessera-parity-score | tessera-parity-done-4 | tessera-parity-done-6 | tessera-parity-done-7 | \
      tessera-parity-done-9 | tessera-parity-done-11 | tessera-parity-done-13 | tessera-parity-done-14 | \
      tessera-parity-done-15)
      step=${3#tessera-parity-} ;;
  esac
fi
[ -n "$step" ] || { echo "fake ccjin: unexpected call: $*" >&2; exit 2; }
echo "$*" >>ccjin.log
sh zone-stand-in.sh "harness_$step" >&2 || exit 1
