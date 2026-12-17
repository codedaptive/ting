// codechi:test zut
//! String-named specifiers: quotes removed, escapes decoded.

use super::unquote_specifier::unquote_specifier;

#[test]
fn an_unquoted_name_is_unchanged() {
    assert_eq!(unquote_specifier("foo"), "foo");
}

#[test]
fn quotes_are_removed() {
    assert_eq!(unquote_specifier("\"my-fn\""), "my-fn");
    assert_eq!(unquote_specifier("'a b'"), "a b");
}

#[test]
fn escapes_are_decoded() {
    assert_eq!(unquote_specifier(r#""a\nb\t""#), "a\nb\t");
    assert_eq!(unquote_specifier(r#""é\x41\u{1f600}""#), "éA😀");
    assert_eq!(unquote_specifier(r#""q\"q\\""#), "q\"q\\");
    assert_eq!(unquote_specifier(r#""a\-b""#), "a-b");
}

#[test]
fn a_malformed_escape_keeps_its_letter() {
    assert_eq!(unquote_specifier(r#""\u12""#), "u12");
    assert_eq!(unquote_specifier(r#""\xZZ""#), "xZZ");
    assert_eq!(unquote_specifier(r#""\u{}""#), "u{}");
}
