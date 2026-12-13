//! `in_ranges`: is a code point inside a flattened range table?

/// Whether `code_point` lies inside any `[first, last]` pair of `ranges` (flattened `first, last, first, last, ...`).
pub(crate) fn in_ranges(code_point: u32, ranges: &[u32]) -> bool {
    ranges
        .chunks_exact(2)
        .any(|r| code_point >= r[0] && code_point <= r[1])
}
