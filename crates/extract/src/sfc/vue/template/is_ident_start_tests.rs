// codechi:test zut
use super::is_ident_start;

#[test]
fn letters_underscore_and_dollar_start_an_identifier() {
    for b in [b'a', b'Z', b'_', b'$'] {
        assert!(is_ident_start(Some(&b)));
    }
    for b in [b'1', b'.', b' ', 0xFF] {
        assert!(!is_ident_start(Some(&b)));
    }
    assert!(!is_ident_start(None));
}
