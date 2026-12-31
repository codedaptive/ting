// codechi:test zut
//! Tests for is_ident_char.
use super::is_ident_char::is_ident_char;

#[test]
fn identifier_characters_include_unicode_letters_and_numbers() {
    for c in ['a', 'Z', '4', '_', '$', 'é', '中', '٣'] { assert!(is_ident_char(c), "{c}"); }
    for c in ['-', ' ', '.', '\u{301}', '🦀'] { assert!(!is_ident_char(c), "{c}"); }
}
