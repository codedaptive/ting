// codechi:test rit
use super::resolve_swift_qualified_supertype::resolve_swift_qualified_supertype;
use super::swift_memo::SwiftMemo;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

const A: &str = "A.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_declaration_on_the_dotted_path_or_none() {
    let ctx = swift_project(&[(A, "enum Kit {\n    class Runner {}\n}\n")]);
    let memo = SwiftMemo::default();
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
    let found = resolve_swift_qualified_supertype(&at("Kit.Runner"), &ctx, &memo)
        .expect("Kit.Runner is declared");
    assert_eq!(found.target_node_id, node_at(&ctx, A, 2).id);
    assert_eq!(found.resolved_by, ResolvedBy::QualifiedName);
    assert!(resolve_swift_qualified_supertype(&at("Kit.Missing"), &ctx, &memo).is_none());
}
