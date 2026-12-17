// codechi:test zut
use super::is_go_ident;

#[test]
fn letters_underscores_and_digits_after_the_first_are_one_identifier() {
    // Fork name-matcher.ts:3099, `/^[A-Za-z_]\w*$/`.
    assert!(is_go_ident("Handler"));
    assert!(is_go_ident("_x9"));
}

#[test]
fn a_leading_digit_a_dot_a_non_ascii_letter_or_nothing_is_not() {
    // Fork name-matcher.ts:3099: `\w` is ASCII.
    assert!(!is_go_ident("9x"));
    assert!(!is_go_ident("http.Handler"));
    assert!(!is_go_ident("é"));
    assert!(!is_go_ident(""));
}
