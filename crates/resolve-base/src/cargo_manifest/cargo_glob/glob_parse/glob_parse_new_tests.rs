// codechi:test zit
use super::GlobParse;

#[test]
fn cargo_glob_delimiter_lookup_ignores_quotes_classes_and_escapes() {
    let input: Vec<_> = r#"("x)y"[)]\))"#.encode_utf16().collect();
    let parser = GlobParse::new(&input);
    assert_eq!(parser.ends[0], Some(input.len() - 1));
    assert!(parser.ends.iter().skip(1).all(Option::is_none));
}
