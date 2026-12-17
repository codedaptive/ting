// codechi:test zut
//! `is_ident_start` is the fork's `[A-Za-z_$]`.

use super::is_ident_start::is_ident_start;

// Fork dart-local-scope.ts:270,319,344: a letter, `_` or `$` starts an identifier.
#[test]
fn zut_letters_underscore_and_dollar_start_identifiers() {
    for b in [b'a', b'Q', b'_', b'$'] {
        assert!(is_ident_start(b), "{}", char::from(b));
    }
}

// Fork dart-local-scope.ts:270,319,344: a digit or punctuation does not.
#[test]
fn zut_digits_and_punctuation_do_not() {
    for b in [b'0', b'7', b'.', b' ', 0xc3] {
        assert!(!is_ident_start(b), "{b:#x}");
    }
}
