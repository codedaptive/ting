//! `point_row_col`: a tree-sitter position as the index's numbers.

use tree_sitter::Point;

/// The 0-based row and UTF-8 byte column of `point` as `u32`, saturating at `u32::MAX` (a source that long is past
/// every size limit the indexer reads).
pub(super) fn point_row_col(point: Point) -> (u32, u32) {
    (
        u32::try_from(point.row).unwrap_or(u32::MAX),
        u32::try_from(point.column).unwrap_or(u32::MAX),
    )
}
