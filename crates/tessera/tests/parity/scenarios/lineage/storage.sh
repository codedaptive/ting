st_seq=0
st_peak=0
st_samples=0
st_tab=$(printf '\t')

storage_folders() {
  if [ "$layout" = given ]; then
    st_level=1
    while [ "$st_level" -le "$given_reached" ]; do
      printf '%s\tgiven/level-%s\n' "$st_level" "$st_level"
      st_level=$((st_level + 1))
    done
    return
  fi
  printf '1\tclone\n'
  set +f
  for st_folder in "$run_dir"/levels/*; do
    [ -d "$st_folder" ] || continue
    st_name=${st_folder##*/}
    printf '%s\tlevels/%s\n' "$((${st_name%%-*} + 1))" "$st_name"
  done
  set -f
}

storage_dir() {
  case "$1" in
    given/level-*) given_folder "${1#given/level-}" ;;
    *) printf '%s\n' "$run_dir/$1" ;;
  esac
}

storage_rows() {
  [ -d "$3" ] || return 0
  case "$stat_flag" in -f) st_format="%z$st_tab%N" ;; *) st_format="%s$st_tab%n" ;; esac
  (cd "$3" && find . -type f -exec stat "$stat_flag" "$st_format" {} +) 2>/dev/null |
    awk -F '\t' -v area="$1" -v prefix="$2" '{ sub(/^\.\//, "", $2); print area "\t" prefix $2 "\t" $1 }'
}

storage_files() {
  storage_rows state graphs/ "$PARITY_STATE/graphs"
  storage_folders | while IFS="$st_tab" read -r st_level st_area; do
    storage_rows "$st_area/.ccting" '' "$(storage_dir "$st_area")/.ccting"
  done
}

storage_peak() {
  st_now=$(awk -F '\t' '{n += $3} END {printf "%.0f\n", n}' "$1") || broke "read $1"
  [ "$st_now" -le "$st_peak" ] || st_peak=$st_now
}

storage_sample() {
  storage_files >"$PARITY_HOME/storage-files" || broke 'write the storage sample'
  storage_peak "$PARITY_HOME/storage-files"
  st_samples=$((st_samples + 1))
}

storage_step() {
  st_seq=$((st_seq + 1))
  st_dir="$out/storage/$(printf %02d "$st_seq")-$1"
  mkdir -p "$st_dir/status" "$st_dir/mirror" || broke "storage folder $1"
  storage_files >"$st_dir/files.tsv" || broke "write $st_dir/files.tsv"
  storage_peak "$st_dir/files.tsv"
  storage_folders >"$st_dir/folders.tsv" || broke "write $st_dir/folders.tsv"
  while IFS="$st_tab" read -r st_level st_area; do
    touch "$st_dir/status/$st_level.json" || broke "write status/$st_level.json"
    tool cli "$(storage_dir "$st_area")" status -j </dev/null >"$st_dir/status/$st_level.json" 2>"$st_dir/status/$st_level.err"
    printf '%s\n' "$?" >"$st_dir/status/$st_level.exit" || broke "write status/$st_level.exit"
  done <"$st_dir/folders.tsv"
  while IFS="$st_tab" read -r st_area st_name st_bytes; do
    st_file="$st_dir/mirror/$st_area/$st_name"
    mkdir -p "${st_file%/*}" && touch "$st_file" || broke "write mirror/$st_area/$st_name"
  done <"$st_dir/files.tsv"
  [ "$st_samples" -gt 0 ] || st_peak=unknown
  printf '%s\n' "$st_peak" >"$st_dir/peak.txt" || broke "write $st_dir/peak.txt"
  st_peak=0
  st_samples=0
}

storage_removed() {
  storage_step pre-removed
  git -C "$clone" worktree remove --force "$deep" || broke "remove level $label"
  storage_sample
  storage_step removed
}

size() {
  key=$1; shift
  find "$@" -type f -exec sh -c '
    flag=$1; fmt=$2; shift 2
    if bytes=$(stat "$flag" "$fmt" "$@" 2>/dev/null); then
      printf "%s\n" "$bytes"
      exit $?
    fi
    for file do
      if result=$(stat "$flag" "$fmt" "$file" 2>&1); then
        printf "%s\n" "$result" || exit 1
      elif [ -e "$file" ]; then
        printf "%s\n" "$result" >&2
        exit 1
      fi
    done
  ' size "$stat_flag" "$stat_fmt" {} + >"$run_dir/home/bytes" || broke "size $key"
  fact "$facts" "kb_$key" "$(awk '{n+=$1} END {print int((n+1023)/1024)}' "$run_dir/home/bytes")"
}

sizes() {
  stage=sizes
  if [ "$layout" = given ]; then
    size levels $given_levels
    size index $given_levels -path '*/.ccting/*'
  else
    size clone "$clone"
    size levels "$run_dir/levels"
    size index "$run_dir" -path '*/.ccting/*'
  fi
  if [ -d "$expected" ]; then size expected "$expected"; else fact "$facts" kb_expected 0; fi
  size state "$PARITY_STATE"
}
