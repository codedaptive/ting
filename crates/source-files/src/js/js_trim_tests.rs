// codechi:test zut
use super::js_trim;

#[test]
fn trims_javascript_whitespace_from_both_ends() {
    assert_eq!(js_trim(b" \t a b \r"), b"a b");
    assert_eq!(js_trim(b"   "), b"");
    assert_eq!(js_trim(b""), b"");
    assert_eq!(js_trim(&[0xA0, b'x', 0xA0]), b"x");
}
