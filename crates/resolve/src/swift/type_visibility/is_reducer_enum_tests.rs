// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_case_of_an_enum_marked_reducer() {
    let ctx = swift_project(&[(
        A,
        "@Reducer\nenum Path {\n    case detail(Int)\n}\nenum Plain {\n    case a\n}\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert!(t.is_reducer_enum(&node_at(&ctx, A, 3)));
    assert!(!t.is_reducer_enum(&node_at(&ctx, A, 6)));
}
