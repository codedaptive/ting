// codechi:test zut
use super::match_brace;

#[test]
fn counts_nested_braces() {
    assert_eq!(match_brace(b"{ a { b } c }", 0), Some(12));
    assert_eq!(match_brace(b"x{}", 1), Some(2));
}

#[test]
fn skips_braces_in_literals_and_comments() {
    let src = br#"{ var s = "}\"}"; var c = '{'; // }
/* } */ }"#;
    assert_eq!(match_brace(src, 0), Some(src.len() - 1));
}

#[test]
fn an_unbalanced_brace_is_none() {
    assert_eq!(match_brace(b"{ { }", 0), None);
    assert_eq!(match_brace(b"{ \"}", 0), None);
    assert_eq!(match_brace(b"{ /* } ", 0), None);
}
