// codechi:test zit
//! Tests for `OffsetMap::utf8_byte` in both encodings.

use crate::tree_sitter::{OffsetMap, ParseEncoding};

#[test]
fn utf16_offsets_map_code_units_to_utf8_character_starts() {
    let map = OffsetMap::new("aé中😀\r\nb", ParseEncoding::Utf16);
    for (input, expected) in [
        (0, 0), (1, 0), (2, 1), (3, 1), (4, 3), (5, 3), (6, 6),
        (7, 6), (8, 6), (9, 6), (10, 10), (12, 11), (14, 12),
        (16, 13), (17, 13), (100, 13),
    ] {
        assert_eq!(map.utf8_byte(input), expected, "tree byte {input}");
    }
}

#[test]
fn utf8_offsets_are_identity_even_beyond_the_end() {
    let map = OffsetMap::new("aé中😀\r\nb", ParseEncoding::Utf8);
    for offset in [0, 1, 2, 7, 13, 500] {
        assert_eq!(map.utf8_byte(offset), offset);
    }
}

#[test]
fn empty_utf16_source_clamps_offsets_to_zero() {
    let map = OffsetMap::new("", ParseEncoding::Utf16);
    assert_eq!(map.utf8_byte(0), 0);
    assert_eq!(map.utf8_byte(10), 0);
}

#[test]
fn empty_utf8_source_still_uses_identity() {
    let map = OffsetMap::new("", ParseEncoding::Utf8);
    assert_eq!(map.utf8_byte(0), 0);
    assert_eq!(map.utf8_byte(10), 10);
}
