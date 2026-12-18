// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;

const A: &str = "A.swift";
const SRC: &str = "enum API {
    struct Model {}
}
enum Web {
    struct Model {}
}
struct Free {}
";

fn site() -> UnresolvedRef {
    uref(
        "f",
        "Model",
        EdgeKind::References.into(),
        "C.swift",
        Language::Swift,
        1,
    )
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_qualified_name_picks_its_path_and_a_bare_one_its_scope() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let r = site();
    let id = |name: &str, written: &str, from: Option<&Node>| {
        t.declaration_for(name, written, &r, from, None)
            .map(|n| n.id)
    };
    assert_eq!(id("Model", "API.Model", None), Some(node_at(&ctx, A, 2).id));
    assert_eq!(id("Model", "Web.Model", None), Some(node_at(&ctx, A, 5).id));
    assert_eq!(id("Model", "Model", None), None);
    assert_eq!(id("Free", "Free", None), Some(node_at(&ctx, A, 7).id));
    let web = node_at(&ctx, A, 4);
    assert_eq!(
        id("Model", "Model", Some(&web)),
        Some(node_at(&ctx, A, 5).id)
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_visibility_filter_drops_what_the_caller_cannot_see() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let hidden = |_: &Node| false;
    assert!(t
        .declaration_for("Free", "Free", &site(), None, Some(&hidden))
        .is_none());
}
