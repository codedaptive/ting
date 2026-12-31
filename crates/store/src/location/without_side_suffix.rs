use super::SQLITE_SIDE_SUFFIXES;

pub(super) fn without_side_suffix(name: &str) -> &str {
    SQLITE_SIDE_SUFFIXES
        .iter()
        .find_map(|suffix| name.strip_suffix(suffix))
        .unwrap_or(name)
}
