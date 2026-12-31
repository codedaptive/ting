// codechi:test zut
//! Fork `closingText` cases.
use super::closing_text::closing_text;

#[test]
fn counts_nested_text_tags() {
    let s = b"<text>a<text>b</text>c</text>!";
    assert_eq!(closing_text(s, 0, s.len()), Some(22));
}
#[test]
fn missing_or_outside_limit_is_none() {
    let s = b"<text>x</text>";
    assert_eq!(closing_text(s, 0, 7), None);
    assert_eq!(closing_text(b"<text>x", 0, 7), None);
}
