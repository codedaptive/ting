// codechi:test zut
use super::matching;

#[test]
fn matches_nested_pairs_past_literals() {
    assert_eq!(matching(b"{ a { '}' } \"}\" } x", 0, b'{', b'}'), Some(16));
    assert_eq!(matching(b"<A<B>, C>::f", 0, b'<', b'>'), Some(8));
    assert_eq!(matching(b"(a(b)", 0, b'(', b')'), None);
}
