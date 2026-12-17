// codechi:test zut
use super::extract_quoted_values::extract_quoted_values;

#[test]
fn both_quotes_are_read_and_empty_values_dropped() {
    assert_eq!(
        extract_quoted_values(" \"app\", 'crates/*' , \"\", \" lib \" "),
        ["app", "crates/*", "lib"]
    );
    assert_eq!(extract_quoted_values(r#""a\"b""#), ["a\"b"]);
}
