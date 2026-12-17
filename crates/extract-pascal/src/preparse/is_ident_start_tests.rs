// codechi:test zut
use super::is_ident_start::is_ident_start;

#[test]
fn ident_start_takes_letters_underscore_amp_and_non_ascii() {
    for c in ['a', 'Z', '_', '&', 'é'] {
        assert!(is_ident_start(c as u16), "{c}");
    }
    assert!(is_ident_start(0xD83D));
}

#[test]
fn ident_start_refuses_digits_and_punctuation() {
    for c in ['0', '9', '$', '@', '[', '`', '{', ' '] {
        assert!(!is_ident_start(c as u16), "{c}");
    }
    assert!(!is_ident_start(0));
}
