// codechi:test zut
//! Fork `blank` cases.
use super::blank_span::blank_span;

#[test]
fn blanks_only_range_and_preserves_crlf() {
    let mut out: Vec<u16> = "ab\r\ncd!".encode_utf16().collect();
    blank_span(&mut out, 1, 6);
    assert_eq!(String::from_utf16(&out).unwrap(), "a \r\n  !");
}
#[test]
fn empty_range_is_unchanged() {
    let mut out = vec![65, 66];
    blank_span(&mut out, 1, 1);
    assert_eq!(out, [65, 66]);
}
