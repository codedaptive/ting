// codechi:test zut
use super::is_ident_char::is_ident_char;

#[test]
fn zut_letters_digits_underscores_and_non_ascii_bytes_are_identifier_characters() {
    for c in [b'a', b'Z', b'7', b'_', 0xd0] {
        assert!(is_ident_char(Some(c)), "{c}");
    }
    for c in [b' ', b':', b'(', b'\''] {
        assert!(!is_ident_char(Some(c)), "{c}");
    }
    assert!(!is_ident_char(None));
}
