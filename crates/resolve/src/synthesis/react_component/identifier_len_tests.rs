// codechi:test zut
use super::identifier_len::identifier_len;

// `/^[A-Za-z_$][\w$]*/`, 4fdda779 frameworks/react.ts:1661, :1703, :1747, with JavaScript's ASCII `\w`.

#[test]
fn identifier_at_the_start() {
    assert_eq!(identifier_len("abc def"), 3);
    assert_eq!(identifier_len("$a_1-"), 4);
}

#[test]
fn no_identifier_starts_with_a_digit() {
    assert_eq!(identifier_len("1a"), 0);
}

#[test]
fn empty_text_has_none() {
    assert_eq!(identifier_len(""), 0);
}

#[test]
fn letters_past_ascii_are_no_identifier_chars() {
    assert_eq!(identifier_len("\u{e9}a"), 0);
    assert_eq!(identifier_len("a\u{e9}"), 1);
}
