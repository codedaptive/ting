absolute_folder() {
  [ -n "$1" ] || return 1
  case "$1" in
    /*) folder_prefix="$1" ;;
    *) folder_cwd=$(pwd -P) || return 1; folder_prefix="$folder_cwd/$1" ;;
  esac
  set --
  while [ ! -d "$folder_prefix" ]; do
    [ ! -e "$folder_prefix" ] || return 1
    set -- "${folder_prefix##*/}" "$@"
    folder_prefix="${folder_prefix%/*}"
    folder_prefix="${folder_prefix:-/}"
  done
  folder_normal=$(cd -P -- "$folder_prefix" && pwd -P) || return 1
  folder_normal="${folder_normal%/}"
  for folder_part do
    case "$folder_part" in
      ''|.) ;;
      ..) folder_normal="${folder_normal%/*}" ;;
      *) folder_normal="$folder_normal/$folder_part" ;;
    esac
  done
  printf '%s\n' "${folder_normal:-/}"
}
