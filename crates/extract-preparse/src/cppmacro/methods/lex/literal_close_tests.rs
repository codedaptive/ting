// codechi:test zut
use super::literal_close;

#[test]
fn ends_past_the_quote_or_the_newline() {
    assert_eq!(literal_close(br#""a\"b" x"#, 0), 6);
    assert_eq!(literal_close(b"')' x", 0), 3);
    assert_eq!(literal_close(b"\"ab\ncd", 0), 4);
    assert_eq!(literal_close(b"\"ab", 0), 3);
    assert_eq!(literal_close(b"\"a\\", 0), 3);
}
