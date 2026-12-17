// codechi:test zut
use super::quoted_paren_close;

#[test]
fn skips_literals_and_escapes() {
    assert_eq!(quoted_paren_close(b"(a, \")\", ')') x", 0), Some(12));
    assert_eq!(quoted_paren_close(b"(\"\\\")\")", 0), Some(6));
    assert_eq!(quoted_paren_close(b"((a)", 0), None);
}
