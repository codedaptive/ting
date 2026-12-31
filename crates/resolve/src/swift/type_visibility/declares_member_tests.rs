// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const SRC: &str = "class Base {
    func inherited() {}
}
class Tool: Base {
    func own() {}
    enum Inner {
        case `in`
        func deep() {}
    }
}
extension Tool {
    func added() {}
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn own_extension_and_inherited_members_count_a_nested_types_do_not() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let tool = node_at(&ctx, A, 4);
    for member in ["own", "added", "inherited"] {
        assert!(t.declares_member(&tool, "Tool", member), "{member}");
    }
    assert!(!t.declares_member(&tool, "Tool", "deep"));
    assert!(!t.declares_member(&tool, "Tool", "missing"));
    let inner = node_at(&ctx, A, 6);
    assert!(t.declares_member(&inner, "Tool::Inner", "in"));
}
