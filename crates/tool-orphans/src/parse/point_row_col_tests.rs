// codechi:test zut
use tree_sitter::Point;

use super::point_row_col::point_row_col;

#[test]
fn row_and_column_are_kept_as_given() {
    assert_eq!(point_row_col(Point { row: 7, column: 13 }), (7, 13));
}

#[cfg(target_pointer_width = "64")]
#[test]
fn values_past_u32_saturate() {
    assert_eq!(point_row_col(Point { row: usize::MAX, column: usize::MAX }), (u32::MAX, u32::MAX));
}
