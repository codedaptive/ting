// codechi:test rit
use super::resolve_swift_type_call::resolve_swift_type_call;
use super::swift_memo::SwiftMemo;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;

const A: &str = "A.swift";
const SRC: &str = "class Base {
    static func shared() {}
}
struct TestHelpers {
    static func make(a: Int) {}
    static func make(b: Int) {}
    static func once() {}
}
class Sub: Base {
}
";

fn call(name: &str) -> UnresolvedRef {
    uref(
        "f",
        name,
        EdgeKind::Calls.into(),
        "B.swift",
        Language::Swift,
        1,
    )
}

fn target(name: &str, fits: &dyn Fn(&Node) -> Option<bool>) -> Option<Option<String>> {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    resolve_swift_type_call(&call(name), &ctx, &memo, fits).map(|t| t.map(|f| f.target_node_id))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn own_and_inherited_members_land_and_a_missing_one_lands_nowhere() {
    let ctx = swift_project(&[(A, SRC)]);
    let none = |_: &Node| None;
    assert_eq!(
        target("TestHelpers.once", &none),
        Some(Some(node_at(&ctx, A, 7).id))
    );
    assert_eq!(
        target("Sub.shared", &none),
        Some(Some(node_at(&ctx, A, 2).id))
    );
    assert_eq!(target("TestHelpers.missing", &none), Some(None));
    assert_eq!(target("JSONDecoder.decode", &none), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn labels_pick_an_overload_else_the_first_declared() {
    let ctx = swift_project(&[(A, SRC)]);
    let b_fits = |n: &Node| Some(n.start_line == 6);
    assert_eq!(
        target("TestHelpers.make", &b_fits),
        Some(Some(node_at(&ctx, A, 6).id))
    );
    let none = |_: &Node| None;
    assert_eq!(
        target("TestHelpers.make", &none),
        Some(Some(node_at(&ctx, A, 5).id))
    );
}
