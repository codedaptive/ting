// codechi:test rit
use super::gate_swift_type_target::gate_swift_type_target;
use super::swift_memo::SwiftMemo;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;

const A: &str = "A.swift";
const SRC: &str = "class Operation {}
enum API {
    struct Model {}
}
";

fn gate(r: &UnresolvedRef, target: &str) -> Option<String> {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let found = ResolvedRef::new(r, target, 0.9, ResolvedBy::ExactMatch);
    gate_swift_type_target(Some(found), r, &ctx, &memo).map(|f| f.target_node_id)
}

fn ids() -> (String, String) {
    let ctx = swift_project(&[(A, SRC)]);
    (node_at(&ctx, A, 1).id, node_at(&ctx, A, 3).id)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_supertype_behind_an_external_modules_qualifier_gets_no_target() {
    let (operation, _) = ids();
    let at = |name: &str| {
        uref(
            "x",
            name,
            EdgeKind::Extends.into(),
            "B.swift",
            Language::Swift,
            1,
        )
    };
    assert_eq!(gate(&at("Foundation.Operation"), &operation), None);
    assert_eq!(gate(&at("Operation"), &operation), Some(operation));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_bare_nested_type_out_of_scope_is_dropped_and_other_languages_pass() {
    let (_, model) = ids();
    let swift = uref(
        "x",
        "Model",
        EdgeKind::References.into(),
        "B.swift",
        Language::Swift,
        1,
    );
    assert_eq!(gate(&swift, &model), None);
    let kotlin = uref(
        "x",
        "Model",
        EdgeKind::References.into(),
        "B.kt",
        Language::Kotlin,
        1,
    );
    assert_eq!(gate(&kotlin, &model), Some(model));
}
