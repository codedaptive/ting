// codechi:test zut
use super::scope_paren_end;

#[test]
fn closes_nested_groups_past_literals() {
    assert_eq!(scope_paren_end(b"(a(b)\")\") x", 0), Some(9));
    assert_eq!(scope_paren_end(b"(default) {", 0), Some(9));
    assert_eq!(scope_paren_end(b"(a(b)", 0), None);
}
