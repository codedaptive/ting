absolute_folder() {
  case "$1" in
    /*) folder_rest="$1/" ;;
    *) folder_rest="$(pwd)/$1/" ;;
  esac
  folder_normal=
  while [ -n "$folder_rest" ]; do
    folder_part="${folder_rest%%/*}"
    folder_rest="${folder_rest#*/}"
    case "$folder_part" in
      ''|.) ;;
      ..) folder_normal="${folder_normal%/*}" ;;
      *) folder_normal="$folder_normal/$folder_part" ;;
    esac
  done
  printf '%s\n' "${folder_normal:-/}"
}

check_run_folders() {
  set -- "$1"
  if [ -n "${PARITY_GIVEN_CLONE:-}" ]; then
    set -- "$@" "$(absolute_folder "$PARITY_GIVEN_CLONE")"
  fi
  for folder_level in ${PARITY_GIVEN_LEVELS:-}; do
    set -- "$@" "$(absolute_folder "$folder_level")"
  done
  for folder_ancestor do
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
