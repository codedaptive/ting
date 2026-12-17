// codechi:test zut
use super::is_ident_part::is_ident_part;

#[test]
fn ident_part_takes_letters_digits_underscore_and_non_ascii() {
    for c in ['a', 'Z', '_', '0', '9', 'é'] {
        assert!(is_ident_part(c as u16), "{c}");
    }
}

#[test]
fn ident_part_refuses_amp_and_punctuation() {
    for c in ['&', '$', '.', ':', ' '] {
        assert!(!is_ident_part(c as u16), "{c}");
    }
    assert!(!is_ident_part(0));
}
