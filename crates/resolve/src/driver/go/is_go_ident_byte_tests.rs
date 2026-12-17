// codechi:test zut
use super::is_go_ident_byte;

#[test]
fn letters_numerals_and_underscore_are_identifier_bytes() {
    // Fork name-matcher.ts:3421-3423.
    for c in [b'a', b'Z', b'0', b'9', b'_'] {
        assert!(is_go_ident_byte(c));
    }
    for c in [b'.', b' ', b'(', b'-', 0xC3] {
        assert!(!is_go_ident_byte(c));
    }
}
