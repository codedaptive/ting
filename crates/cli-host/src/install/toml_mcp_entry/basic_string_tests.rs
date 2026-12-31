// codechi:test zut
use super::basic_string::basic_string;

#[test]
fn zut_quotes_and_escapes() {
    let rows = [
        (r#"C:\bin\"t".exe"#, r#""C:\\bin\\\"t\".exe""#),
        ("a\u{1}b", r#""a\u0001b""#),
        ("a\tb", r#""a\u0009b""#),
        ("a\u{7F}", r#""a\u007F""#),
    ];
    for (value, expected) in rows {
        assert_eq!(basic_string(value), expected, "{value:?}");
    }
}
