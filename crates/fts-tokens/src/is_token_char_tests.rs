// codechi:test zut
//! `is_token_char`.

use super::is_token_char::is_token_char;

#[test]
fn in_ascii_only_letters_and_digits_are_token_characters() {
    let tokens: String = (0u32..128)
        .filter(|&c| is_token_char(c))
        .map(|c| char::from_u32(c).unwrap())
        .collect();
    assert_eq!(
        tokens,
        "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
    );
}

#[test]
fn letters_numbers_private_use_and_uncovered_code_points_are_token_characters() {
    assert!(is_token_char('é' as u32));
    assert!(is_token_char('中' as u32));
    assert!(is_token_char('Ⅻ' as u32)); // Nl
    assert!(is_token_char(0xE000)); // Co
    assert!(is_token_char(0x10_FFFF)); // category 0
}

#[test]
fn marks_symbols_and_spaces_are_not() {
    assert!(!is_token_char(0x0301));
    assert!(!is_token_char('😀' as u32));
    assert!(!is_token_char(0x00A0));
    assert!(!is_token_char(0xFFFD));
}
