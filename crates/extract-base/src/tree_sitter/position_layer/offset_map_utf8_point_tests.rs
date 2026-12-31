// codechi:test zit
//! Tests for `OffsetMap::utf8_point` in both encodings.

use crate::tree_sitter::{OffsetMap, ParseEncoding};
use ::tree_sitter::Point;

#[test]
fn utf16_points_use_utf8_columns_and_newline_rows() {
    let map = OffsetMap::new("aé中😀\r\nb", ParseEncoding::Utf16);
    for (input, expected) in [
        (Point::new(0, 0), Point::new(0, 0)),
        (Point::new(0, 2), Point::new(0, 1)),
        (Point::new(0, 3), Point::new(0, 1)),
        (Point::new(0, 4), Point::new(0, 3)),
        (Point::new(0, 6), Point::new(0, 6)),
        (Point::new(0, 8), Point::new(0, 6)),
        (Point::new(0, 10), Point::new(0, 10)),
        (Point::new(0, 12), Point::new(0, 11)),
        (Point::new(1, 0), Point::new(1, 0)),
        (Point::new(1, 2), Point::new(1, 1)),
    ] {
        assert_eq!(map.utf8_point(input), expected, "tree point {input:?}");
    }
}

#[test]
fn utf8_points_are_identity_even_beyond_the_source() {
    let map = OffsetMap::new("aé中😀\r\nb", ParseEncoding::Utf8);
    for point in [Point::new(0, 0), Point::new(0, 7), Point::new(1, 5), Point::new(10, 500)] {
        assert_eq!(map.utf8_point(point), point);
    }
}

#[test]
fn empty_source_origin_is_unchanged_in_both_encodings() {
    for encoding in [ParseEncoding::Utf8, ParseEncoding::Utf16] {
        let map = OffsetMap::new("", encoding);
        assert_eq!(map.utf8_point(Point::new(0, 0)), Point::new(0, 0));
    }
}
