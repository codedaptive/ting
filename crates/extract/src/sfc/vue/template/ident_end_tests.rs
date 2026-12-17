// codechi:test zut
use super::ident_end;

#[test]
fn runs_over_word_characters_and_dollars() {
    assert_eq!(ident_end(b"$route.x", 0, 8), 6);
    assert_eq!(ident_end(b"a_1(", 0, 4), 3);
    assert_eq!(ident_end(b"abc", 0, 2), 2, "not past `end`");
    assert_eq!(ident_end(b"-a", 0, 2), 0);
}
