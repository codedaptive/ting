// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_extension_is_one_a_class_or_struct_is_not() {
    let ctx = swift_project(&[(A, "extension View {\n}\nclass C {\n}\nstruct S {\n}\n")]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert!(t.is_extension(&node_at(&ctx, A, 1)));
    assert!(!t.is_extension(&node_at(&ctx, A, 3)));
    assert!(!t.is_extension(&node_at(&ctx, A, 5)));
}
