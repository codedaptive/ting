// codechi:test zut
use super::skip_string;

#[test]
fn skips_to_past_the_closing_quote() {
    assert_eq!(skip_string(br#"'a(b)' x"#, 0, 8), 6);
    assert_eq!(skip_string(br#""a\"b" x"#, 0, 8), 6);
    assert_eq!(skip_string(b"'open", 0, 5), 5);
    assert_eq!(skip_string(b"'ab' ", 0, 3), 3, "bounded by `end`");
}
