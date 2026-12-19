// codechi:test zut
use super::not_member::not_member;

#[test]
fn member_prefix() {
    for (before, expected) in [("", true), ("x. ", false), ("x + ", true)] {
        assert_eq!(not_member(before), expected, "{before:?}");
    }
}
