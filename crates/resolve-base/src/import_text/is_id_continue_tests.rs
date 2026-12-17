// codechi:test zit
//! Identifier characters, ASCII and Unicode.

use super::is_id_continue::is_id_continue;
use super::is_id_start::is_id_start;

#[test]
fn ascii_identifier_characters() {
    assert!(is_id_start('a') && is_id_start('Z') && is_id_start('$') && is_id_start('_'));
    assert!(!is_id_start('1') && !is_id_start('-') && !is_id_start(' '));
    assert!(is_id_continue('1') && is_id_continue('_') && is_id_continue('$'));
    assert!(!is_id_continue('-') && !is_id_continue('.') && !is_id_continue('{'));
}

#[test]
fn unicode_letters_start_and_digits_continue() {
    assert!(is_id_start('é') && is_id_start('日') && is_id_continue('日'));
    assert!(is_id_continue('\u{200c}') && is_id_continue('٣'));
    assert!(!is_id_start('٣') && !is_id_start('€'));
}
