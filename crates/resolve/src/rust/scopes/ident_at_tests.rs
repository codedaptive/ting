// codechi:test zut
use super::ident_at::ident_at;

#[test]
fn an_identifier_starts_with_a_letter_or_underscore() {
    assert_eq!(ident_at("let _x1 = 2;", 4), Some("_x1"));
    assert_eq!(ident_at("let _x1 = 2;", 10), None);
    assert_eq!(ident_at("f(a)", 1), None);
    assert_eq!(ident_at("ab", 2), None);
}
