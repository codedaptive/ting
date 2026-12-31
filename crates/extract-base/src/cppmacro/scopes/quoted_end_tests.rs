// codechi:test zut
use super::quoted_end;

#[test]
fn ends_past_the_quote_at_the_newline_or_at_the_end() {
    assert_eq!(quoted_end(br#""a\"b" x"#, 0), 6);
    assert_eq!(quoted_end(b"'}' x", 0), 3);
    assert_eq!(quoted_end(b"\"ab\ncd\"", 0), 3);
    assert_eq!(quoted_end(b"\"a\\\r\nb\" x", 0), 7);
    assert_eq!(quoted_end(b"\"ab", 0), 3);
}
