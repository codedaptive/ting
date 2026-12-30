given_setup() {
  clone=${PARITY_GIVEN_CLONE:-}; given_levels=${PARITY_GIVEN_LEVELS:-}; given_reached=0
  [ -n "$clone" ] || given_usage 'PARITY_GIVEN_CLONE is empty'
  [ -n "$given_levels" ] || given_usage 'PARITY_GIVEN_LEVELS is empty'
  set -- $given_levels
  [ "$#" = "$label" ] || given_usage "PARITY_GIVEN_LEVELS names $# folders, $shape has $label levels"
  given_git=$(given_common_dir "$clone") || given_usage "PARITY_GIVEN_CLONE is not a git clone: $clone"
  for given_dir do
    [ "$(given_common_dir "$given_dir")" = "$given_git" ] || given_usage "not a worktree of $clone: $given_dir"
    given_dirty=$(git -C "$given_dir" status --porcelain --untracked-files=no) && [ -z "$given_dirty" ] ||
      given_usage "dirty folder: $given_dir"
  done
}

given_usage() {
  echo "run-shape: $1" >&2
  exit 2
}

given_common_dir() {
  (given_common=$(git -C "$1" rev-parse --git-common-dir 2>/dev/null) && cd "$1" && cd "$given_common" && pwd -P)
}

given_folder() {
  given_n=$1
  set -- $given_levels
  shift "$((given_n - 1))"
  printf '%s\n' "$1"
}

given_branches() {
  given_names=
  for given_dir in $given_levels; do
    given_names="${given_names:+$given_names }$(git -C "$given_dir" symbolic-ref --short HEAD)" || return 1
  done
  printf '%s\n' "$given_names"
}

given_first_level() {
  stage=level_1
  deep=$(given_folder 1)
  given_trunk=$(git -C "$clone" config --get ccvcslib.trunk) || broke 'read trunk'
  fact "$facts" trunk "$given_trunk"
  fact "$facts" commit_level_1 "$(git -C "$deep" rev-parse HEAD)"
  sparse_facts 1
  given_inheritance 1 "$deep" ''
  given_reached=1
  first_index "$deep"
}

given_levels() {
  k=0
  while [ "$k" -lt "$last" ]; do
    k=$((k + 1)); parent=$deep; deep=$(given_folder "$((k + 1))")
    stage=level_$k
    fact "$facts" "commit_level_$((k + 1))" "$(git -C "$deep" rev-parse HEAD)"
    branch=$(git -C "$deep" symbolic-ref --short HEAD) || broke 'read the branch'
    given_parent=$(git -C "$clone" config --get "branch.$branch.ccvcslibParent") || broke "read the parent of $branch"
    fact "$facts" "parent_level_$((k + 1))" "$given_parent"
    sparse_facts "$((k + 1))"
    given_inheritance "$((k + 1))" "$deep" "$given_parent"
    given_reached=$((k + 1))
    rss_start "$((k + 1))"
    since=$(date +%s)
    level_ready "$k"
    [ "$label" -lt 4 ] || [ "$((k + 1))" -ne "$label" ] ||
      parent_moves "$deep" "$parent" "$(git -C "$parent" symbolic-ref --short HEAD)"
    [ "$((k + 1))" -eq "$label" ] || rss_stop "$((k + 1))"
  done
}

given_words() {
  set -- $1
  echo "${*:-none}"
}

given_tree() {
  git -C "$1" ls-tree -r --name-only "$2" -- parity-lineage || broke "list parity-lineage at $2"
}

given_diff() {
  git -C "$1" diff --name-only --no-renames "$2" HEAD -- parity-lineage || broke "diff $2"
}

given_only() {
  given_own=" $(given_words "$2") "
  for given_file in $1; do
    case "$given_own" in *" $given_file "*) ;; *) printf '%s\n' "$given_file" ;; esac
  done
}

given_inheritance() {
  if [ -z "$3" ]; then
    given_held=$(given_tree "$2" HEAD) || exit 1
    fact "$facts" "inheritance_level_$1" "trunk: own layer only; holds $(given_words "$given_held")"
    return
  fi
  given_tip=$(git -C "$2" rev-parse --verify -q "refs/heads/$3^{commit}") || broke "read the tip of $3"
  given_held=$(given_tree "$2" "$given_tip") || exit 1
  if git -C "$2" merge-base --is-ancestor "$given_tip" HEAD; then
    given_changed=$(given_diff "$2" "$given_tip") || exit 1
    fact "$facts" "inheritance_level_$1" "own commits: $(given_words "$given_changed"); from the parent layer alone: $(given_words "$(given_only "$given_held" "$given_changed")")"
    return
  fi
  given_base=$(git -C "$2" merge-base "$given_tip" HEAD) || broke "no merge base with $3"
  given_changed=$(given_diff "$2" "$given_base") || exit 1
  given_pinned=$(given_tree "$2" "$given_base") || exit 1
  fact "$facts" "inheritance_level_$1" "parent $3 ($(printf %.12s "$given_tip")) is not an ancestor of HEAD; pinned at the merge base $(printf %.12s "$given_base"); own commits since it: $(given_words "$given_changed"); from the parent layer at the merge base alone: $(given_words "$(given_only "$given_pinned" "$given_changed")"); the parent's tip holds: $(given_words "$given_held")"
}
