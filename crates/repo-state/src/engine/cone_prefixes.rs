pub(super) fn cone_prefixes(patterns: &[String]) -> Vec<String> {
    patterns
        .iter()
        .filter(|line| line.starts_with('/') && line.ends_with('/'))
        .map(|line| line.trim_matches('/'))
        .filter(|dir| !dir.is_empty())
        .map(str::to_owned)
        .collect()
}
