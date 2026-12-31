// codechi:test zut
use super::balanced_end;

#[test]
fn cargo_glob_delimiters_skip_escapes_quotes_and_classes() {
    let input: Vec<_> = r#"(a\)"("[)])rest"#.encode_utf16().collect();
    assert_eq!(balanced_end(&input, 0, 40, 41), Some(10));
    assert_eq!(balanced_end(&[40, 97], 0, 40, 41), None);
}
