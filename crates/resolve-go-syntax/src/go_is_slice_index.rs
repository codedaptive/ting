//! `go_is_slice_index`: whether an index's brackets hold a slice expression's bounds.

use crate::go_split_top_level::go_split_top_level;

/// Whether the text inside an index's brackets is `lo:hi` (a `:` outside nested brackets), not one index (fork
/// `goIsSliceIndex`, `src/resolution/name-matcher.ts:27623-27626`).
pub fn go_is_slice_index(inner: &str) -> bool {
    go_split_top_level(inner, ":").len() > 1
}
