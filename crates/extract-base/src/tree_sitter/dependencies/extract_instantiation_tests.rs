// codechi:test rit
use super::super::{callable_test_support::CallableFixture, extract_tree_sitter};
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
fn qualified_generic_constructors_name_the_bare_class_and_keep_child_calls() {
    let result = extract_tree_sitter(
        "test.ts",
        "new ns.Widget<Item>(make());",
        &CallableFixture::default(),
    );
    let refs = &result.unresolved_references;
    assert_eq!(
        refs.iter()
            .map(|r| (&*r.reference_name, r.reference_kind))
            .collect::<Vec<_>>(),
        [
            ("Widget", ReferenceKind::Edge(EdgeKind::Instantiates)),
            ("make", ReferenceKind::Edge(EdgeKind::Calls))
        ]
    );
    assert!(refs.iter().all(|r| r.from_node_id == result.nodes[0].id));
}
