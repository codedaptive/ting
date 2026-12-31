// codechi:test zut
//! `is_space` reads one byte of the blanked code as the fork's `\s`.

use super::is_space::is_space;

// Fork dart-local-scope.ts:426,434: the ASCII blanks, vertical tab included.
#[test]
fn zut_ascii_blanks_are_spaces() {
    for b in [b' ', b'\t', b'\n', b'\r', 0x0b, 0x0c] {
        assert!(is_space(b), "{b:#x}");
    }
}

// A UTF-8 byte is never a blank: 0xA0 is the second byte of `à` (C3 A0), not U+00A0.
#[test]
fn zut_bytes_of_multibyte_characters_are_not() {
    for b in [0xa0, 0xc3, 0x85, b'a'] {
        assert!(!is_space(b), "{b:#x}");
    }
}
