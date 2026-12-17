// codechi:test zut
//! `is_word_char` is the fork's ASCII `[\w$]`.

use super::is_word_char::is_word_char;

// Fork dart-local-scope.ts:98,428: letters, digits, `_` and `$`.
#[test]
fn zut_letters_digits_underscore_and_dollar_are_word_characters() {
    for b in [b'a', b'Z', b'0', b'9', b'_', b'$'] {
        assert!(is_word_char(b), "{}", char::from(b));
    }
}

// Fork dart-local-scope.ts:98,428: JavaScript's `\w` is ASCII-only.
#[test]
fn zut_punctuation_and_non_ascii_bytes_are_not() {
    for b in [b'.', b'-', b' ', b'(', 0xc3, 0xa9] {
        assert!(!is_word_char(b), "{b:#x}");
    }
}
