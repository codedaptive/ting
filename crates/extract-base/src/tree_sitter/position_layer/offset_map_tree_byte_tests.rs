// codechi:test zit
use super::{OffsetMap, ParseEncoding};

#[test]
fn zut_utf16_tree_bytes_round_up_inside_characters_and_clamp_at_end() {
    let map = OffsetMap::new("aé€😀\r\nb", ParseEncoding::Utf16);
    for (byte, expected) in [
        (0, 0), (1, 2), (2, 4), (3, 4), (4, 6), (5, 6), (6, 6),
        (7, 10), (8, 10), (9, 10), (10, 10), (11, 12), (12, 14),
        (13, 16), (14, 16), (100, 16),
    ] {
        assert_eq!(map.tree_byte(byte), expected, "UTF-8 byte {byte}");
    }
}

#[test]
fn zut_utf8_tree_bytes_are_identity_including_beyond_end() {
    let map = OffsetMap::new("aé€😀\r\nb", ParseEncoding::Utf8);
    for byte in [0, 1, 2, 7, 14, 100] {
        assert_eq!(map.tree_byte(byte), byte);
    }
}

#[test]
fn zut_empty_sources_follow_each_encodings_end_rule() {
    let utf16 = OffsetMap::new("", ParseEncoding::Utf16);
    let utf8 = OffsetMap::new("", ParseEncoding::Utf8);
    assert_eq!(utf16.tree_byte(0), 0);
    assert_eq!(utf16.tree_byte(10), 0);
    assert_eq!(utf8.tree_byte(0), 0);
    assert_eq!(utf8.tree_byte(10), 10);
}

#[test]
fn zut_utf16_character_boundaries_round_trip() {
    let text = "aé€😀\r\nb";
    let map = OffsetMap::new(text, ParseEncoding::Utf16);
    for byte in text.char_indices().map(|(byte, _)| byte).chain(std::iter::once(text.len())) {
        assert_eq!(map.utf8_byte(map.tree_byte(byte)), byte);
    }
}
