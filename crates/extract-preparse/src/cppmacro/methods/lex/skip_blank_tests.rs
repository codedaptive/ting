// codechi:test zut
use super::skip_blank;

#[test]
fn skips_javascript_whitespace() {
    assert_eq!(skip_blank(b" \t\r\n\xA0x", 0), 5);
    assert_eq!(skip_blank(b"x ", 0), 0);
    assert_eq!(skip_blank(b"x", 3), 3);
}
