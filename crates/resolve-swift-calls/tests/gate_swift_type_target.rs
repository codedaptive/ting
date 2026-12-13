mod support;
use resolve_swift_calls::gate_swift_type_target;
use resolve_type_memo::SwiftMemo;
use support::node_at;
use support::swift_project;
use ::resolve_base_model::test_support::uref;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;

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
