//! `vb_ends_with`: whether one list of name segments ends with another.

/// Whether `tail` is the end of `full`, segment by segment (fork `endsWith`, vbnet-receivers.ts:737-740).
pub(crate) fn vb_ends_with(full: &[String], tail: &[String]) -> bool {
    full.ends_with(tail)
}
