//! `as_strs`: borrowed ids in the slice shape the read traits take.

pub(super) fn as_strs(ids: &[String]) -> Vec<&str> {
    ids.iter().map(String::as_str).collect()
}
