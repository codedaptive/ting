// codechi:test zut
use super::paren_group_end;

#[test]
fn matches_groups_up_to_the_depth() {
    assert_eq!(paren_group_end(b"(a(b)c) x", 0, 2), Some(7));
    assert_eq!(paren_group_end(b"(a(b(c))) x", 0, 2), None);
    assert_eq!(paren_group_end(b"(a(b(c))) x", 0, 3), Some(9));
    assert_eq!(paren_group_end(b"(a\nb", 0, 3), None);
    assert_eq!(paren_group_end(b"x()", 0, 3), None);
}
