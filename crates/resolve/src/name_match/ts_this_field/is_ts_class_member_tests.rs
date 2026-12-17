// codechi:test rit
use super::is_ts_class_member::is_ts_class_member;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn class() -> Node {
    let mut cls = node("class", NodeKind::Class, "Service", "Service", "a.ts", Language::Typescript, 1);
    cls.end_line = 10;
    cls
}

fn member(qualified_name: &str, start: u32, end: u32) -> Node {
    let mut n = node("m", NodeKind::Method, "register", qualified_name, "a.ts", Language::Typescript, start);
    n.end_line = end;
    n
}

// Fork name-matcher.ts:30602-30603: inside the span, owned by the class.
#[test]
fn zut_member_inside_span_with_class_owner() {
    assert!(is_ts_class_member(&member("Service::register", 2, 3), &class()));
}
// Fork :30603 splits the qualifier on `::` and `.`: the last segment is the owner.
#[test]
fn zut_dotted_qualifier_owner_is_last_segment() {
    assert!(is_ts_class_member(&member("src/a.ts::Service::register", 2, 3), &class()));
    assert!(is_ts_class_member(&member("ns.Service::register", 2, 3), &class()));
}
// Fork :30603: a nested class's member is not the outer class's.
#[test]
fn zut_nested_owner_is_not_member() {
    assert!(!is_ts_class_member(&member("Service::Nested::register", 2, 3), &class()));
}
// Fork :30602: the member must lie within the class's lines.
#[test]
fn zut_outside_span_is_not_member() {
    assert!(!is_ts_class_member(&member("Service::register", 9, 11), &class()));
    let mut early = class();
    early.start_line = 3;
    assert!(!is_ts_class_member(&member("Service::register", 2, 4), &early));
}
// Fork :30603: no `::` gives an empty owner.
#[test]
fn zut_unqualified_name_has_no_owner() {
    assert!(!is_ts_class_member(&member("register", 2, 3), &class()));
}
