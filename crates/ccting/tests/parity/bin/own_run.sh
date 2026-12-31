# shellcheck shell=sh
# own_run <root> <disposable-names...>: take exclusive ownership before any clone/index creation.
# Private trap state belongs to this shell only; language runs use a subshell so parents cannot adopt it.
own_run() {
  _owned_root=$1; shift
  _owned_names="state home $*"
  _owned_identity=$(node "$PARITY_DIR/bin/owned_paths.mjs" create "$_owned_root") || exit 2
  trap '_finish_run $?' 0
  trap 'exit 129' HUP
  trap 'exit 130' INT
  trap 'exit 143' TERM
}

_finish_run() {
  _owned_rc=$1
  trap - 0
  trap '' HUP INT TERM
  # Check the root and state/home before asking the adapter to signal anything. A replaced or
  # linked root is no longer ours; an unproven stop leaves every affected resource for inspection.
  if ! node "$PARITY_DIR/bin/owned_paths.mjs" check "$_owned_root" "$_owned_identity" $_owned_names; then
    echo "parity: ownership unproven; retaining $_owned_root" >&2
    exit 1
  fi
  if ! tool stop; then
    echo "parity: stop unproven; retaining $_owned_root" >&2
    exit 1
  fi
  # clean copies and proves every tool log before deleting any disposable resource. A failed
  # archive leaves all sources and resources; an incomplete new artifact is retained as evidence.
  if ! node "$PARITY_DIR/bin/owned_paths.mjs" clean "$_owned_root" "$_owned_identity" $_owned_names; then
    echo "parity: cleanup failed; inspect retained resources at $_owned_root" >&2
    _owned_rc=1
  fi
  exit "$_owned_rc"
}
