// codechi:test zut
use super::literal_end;

#[test]
fn reads_strings_and_prefixed_character_literals() {
    assert_eq!(literal_end(b"\"a\\\"b\" x", 0), Some(6));
    assert_eq!(literal_end(b"u8'x' y", 0), Some(5));
    assert_eq!(literal_end(b"L'x'", 0), Some(4));
    assert_eq!(literal_end(b" 'x'", 1), Some(4));
}

#[test]
fn a_digit_separator_or_a_trailing_backslash_is_no_literal() {
    assert_eq!(literal_end(b"1'000", 1), None);
    assert_eq!(literal_end(b"\"ab\\", 0), None);
    assert_eq!(literal_end(b"\"ab", 0), Some(3));
    assert_eq!(literal_end(b"x", 0), None);
}
