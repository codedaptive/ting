commit() {
  git -C "$1" -c user.name=parity -c user.email=parity@localhost -c commit.gpgsign=false commit -q -m "$2"
}

add_symbol() {
  file="parity-lineage/Level$2.swift"
  printf 'func parityLineage%s() -> Int { %s }\n' "$2" "$3" >"$1/$file" &&
    git -C "$1" add "$file" && commit "$1" "level $2"
}

make_clone() {
  case "$corpus" in
    moot) clone_corpus "$clone" ;;
    ting) clone_pinned "$PARITY_WORK/corpus-ting" "$TING_CORPUS_COMMIT" "$clone" ;;
    large) clone_pinned "$PARITY_WORK/corpus-large" "$LARGE_CORPUS_COMMIT" "$clone" --no-hardlinks ;;
  esac || return 1
  git -C "$clone" checkout -q -b lineage-develop && mkdir "$clone/parity-lineage" && add_symbol "$clone" 0 0
}

sparse() {
  [ "$layout" = plain ] || git -C "$1" sparse-checkout set --cone "$narrow" parity-lineage
}

cone_expected() {
  [ "$layout" = sparse ] && [ "$sparse_reference" = cone ]
}

sparse_facts() {
  fact "$facts" "sparse_config_level_$1" "core.sparseCheckout=$(git -C "$deep" config --get core.sparseCheckout) core.sparseCheckoutCone=$(git -C "$deep" config --get core.sparseCheckoutCone)"
  patterns=$(git -C "$deep" rev-parse --git-path info/sparse-checkout) || broke 'find the sparse-checkout file'
  case "$patterns" in /*) ;; *) patterns="$deep/$patterns" ;; esac
  patterns=$(paste -s -d ' ' - <"$patterns") || broke 'read the sparse-checkout file'
  fact "$facts" "sparse_patterns_level_$1" "$patterns"
}
