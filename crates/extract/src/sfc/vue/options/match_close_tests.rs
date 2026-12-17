// codechi:test zut
use super::match_close;

#[test]
fn counts_every_bracket_kind() {
    assert_eq!(match_close(b"{ a: [1, (2)], b() {} } x", 0), Some(22));
    assert_eq!(match_close(b"(a]", 0), Some(2), "the kinds are not told apart");
}

#[test]
fn skips_strings_templates_and_comments() {
    let s = b"{ a: '}', b: `${ '}' }`, // }\n /* } */ c }";
    assert_eq!(match_close(s, 0), Some(s.len() - 1));
}

#[test]
fn unbalanced_or_an_unterminated_string_is_none() {
    assert_eq!(match_close(b"{ { }", 0), None);
    assert_eq!(match_close(b"{ 'x }", 0), None);
}
