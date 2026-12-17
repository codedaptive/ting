// codechi:test zut
use super::is_owned_object_kind;

#[test]
fn other_literal_and_container_kinds_are_not_object_kinds() {
    for kind in ["array", "object_pattern", "class_body", "pair"] {
        assert!(!is_owned_object_kind(kind), "{kind}");
    }
}
