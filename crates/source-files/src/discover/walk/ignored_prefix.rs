pub(in crate::discover) fn ignored_prefix(rel: &str, ignores: impl Fn(&str) -> bool) -> bool {
    rel.match_indices('/').any(|(at, _)| ignores(&rel[..=at]))
}
