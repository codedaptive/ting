// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const SRC: &str = "class Outer {
    struct State {}
    func f() {}
}
class Sub: Outer {
    func g() {}
}
class Other {
    func h() {}
}
struct Top {}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_nested_type_is_in_scope_in_its_parent_and_a_subclass_only() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let state = node_at(&ctx, A, 2);
    let depth = |line| t.bare_scope_depth(&state, Some(&node_at(&ctx, A, line)));
    assert_eq!(depth(3), Some(1));
    assert_eq!(depth(6), Some(1));
    assert_eq!(depth(9), None);
    assert_eq!(t.bare_scope_depth(&state, None), None);
    assert_eq!(t.bare_scope_depth(&state, Some(&state)), Some(2));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_top_level_type_is_in_scope_everywhere() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(t.bare_scope_depth(&node_at(&ctx, A, 11), None), Some(0));
}
