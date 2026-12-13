use extract_base_positions::{OffsetMap, ParseEncoding};
use tree_sitter::Point;
#[test]
fn utf16_byte_conversions_round_inside_characters_and_clamp_at_end() {
    let map = OffsetMap::new("aé中😀\r\nb", ParseEncoding::Utf16);
    for (input, expected) in [
        (0, 0),
        (1, 0),
        (2, 1),
        (3, 1),
        (4, 3),
        (5, 3),
        (6, 6),
        (7, 6),
        (8, 6),
        (9, 6),
        (10, 10),
        (12, 11),
        (14, 12),
        (16, 13),
        (17, 13),
        (100, 13),
    ] {
        assert_eq!(map.utf8_byte(input), expected, "tree byte {input}");
    }

    let map = OffsetMap::new("aé€😀\r\nb", ParseEncoding::Utf16);
    for (byte, expected) in [
        (0, 0),
        (1, 2),
        (2, 4),
        (3, 4),
        (4, 6),
        (5, 6),
        (6, 6),
        (7, 10),
        (8, 10),
        (9, 10),
        (10, 10),
        (11, 12),
        (12, 14),
        (13, 16),
        (14, 16),
        (100, 16),
    ] {
        assert_eq!(map.tree_byte(byte), expected, "UTF-8 byte {byte}");
    }

    let utf16 = OffsetMap::new("", ParseEncoding::Utf16);
    let utf8 = OffsetMap::new("", ParseEncoding::Utf8);
    assert_eq!(utf16.tree_byte(0), 0);
    assert_eq!(utf16.tree_byte(10), 0);
    assert_eq!(utf8.tree_byte(0), 0);
    assert_eq!(utf8.tree_byte(10), 10);

    let text = "aé€😀\r\nb";
    let map = OffsetMap::new(text, ParseEncoding::Utf16);
    for byte in text.char_indices().map(|(byte, _)| byte).chain(std::iter::once(text.len())) {
        assert_eq!(map.utf8_byte(map.tree_byte(byte)), byte);
    }
}

#[test]
fn utf8_positions_are_identity_even_beyond_the_end() {
    let map = OffsetMap::new("aé中😀\r\nb", ParseEncoding::Utf8);
    for offset in [0, 1, 2, 7, 13, 500] {
        assert_eq!(map.utf8_byte(offset), offset);
    }

    let map = OffsetMap::new("aé€😀\r\nb", ParseEncoding::Utf8);
    for byte in [0, 1, 2, 7, 14, 100] {
        assert_eq!(map.tree_byte(byte), byte);
    }

    let map = OffsetMap::new("aé中😀\r\nb", ParseEncoding::Utf8);
    for point in [Point::new(0, 0), Point::new(0, 7), Point::new(1, 5), Point::new(10, 500)] {
        assert_eq!(map.utf8_point(point), point);
    }
}

#[test]
fn utf16_points_preserve_rows_and_translate_columns() {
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

    let map = OffsetMap::new("x\n😀a", ParseEncoding::Utf16);
    assert_eq!(map.utf8_point(Point::new(3, 4)), Point::new(3, 4));
}
