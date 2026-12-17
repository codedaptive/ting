// codechi:test zut
use super::is_word;

#[test]
fn is_ascii_letters_digits_and_underscore_only() {
    for b in *b"azAZ09_" {
        assert!(is_word(b));
    }
    for b in [b'$', b'-', b' ', 0xA0, 0xFF] {
        assert!(!is_word(b));
    }
}
