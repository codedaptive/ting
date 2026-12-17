// codechi:test zut
use super::skip_quoted;

#[test]
fn skips_strings_with_escapes() {
    assert_eq!(skip_quoted(br#"'a\'b' x"#, 0), Some(6));
    assert_eq!(skip_quoted(br#"x"a" "#, 1), Some(4));
    assert_eq!(skip_quoted(b"'open", 0), None);
}

#[test]
fn a_template_literal_s_substitutions_may_hold_backticks() {
    let s = b"`a ${ f(`}`) } b` rest";
    assert_eq!(skip_quoted(s, 0), Some(17));
    assert_eq!(skip_quoted(b"`${ unclosed`", 0), None);
}
