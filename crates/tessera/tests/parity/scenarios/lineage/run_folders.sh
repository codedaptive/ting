cannot_resolve_folder() {
  printf 'run-shape: cannot resolve folder: %s\n' "$1" >&2
  exit 2
}

check_run_folders() {
  set -- "$1"
  if [ -n "${PARITY_GIVEN_CLONE:-}" ]; then
    folder_resolved=$(absolute_folder "$PARITY_GIVEN_CLONE") || cannot_resolve_folder "$PARITY_GIVEN_CLONE"
    set -- "$@" "$folder_resolved"
  fi
  for folder_level in ${PARITY_GIVEN_LEVELS:-}; do
    folder_resolved=$(absolute_folder "$folder_level") || cannot_resolve_folder "$folder_level"
    set -- "$@" "$folder_resolved"
  done
  for folder_ancestor do
    case "$folder_ancestor" in
      /*) ;;
      *) cannot_resolve_folder "$folder_ancestor" ;;
    esac
    while [ "$folder_ancestor" != / ]; do
      folder_ancestor=$(dirname "$folder_ancestor")
      folder_entry="${folder_ancestor%/}/.ccting"
      [ -e "$folder_entry" ] || [ -L "$folder_entry" ] || continue
      for folder_own do
        [ "${folder_ancestor%/}" != "${folder_own%/}" ] || continue 2
      done
      printf 'run-shape: a .ccting folder sits above the run: %s; run outside it (it is never deleted)\n' "$folder_entry" >&2
      exit 2
    done
  done
}
