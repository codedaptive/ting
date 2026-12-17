// codechi:test zut
//! Fork `pastBracket` cases.
use super::past_bracket::past_bracket;

#[test]
fn nested_strings_and_comments_do_not_close_early() {
    let s = b"(a[0], \"}\", /* ) */ {x})!";
    assert_eq!(past_bracket(s, 0), Some(s.len() - 1));
    let s = b"(a // )\n + b)!";
    assert_eq!(past_bracket(s, 0), Some(s.len() - 1));
}
#[test]
fn unclosed_bracket_or_comment_returns_none() {
    assert_eq!(past_bracket(b"(a[1]", 0), None);
    assert_eq!(past_bracket(b"(/* )", 0), None);
}
