// codechi:test rit
use super::super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::named,
};
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
fn local_annotations_stay_with_the_callable_and_never_mint_local_symbols() {
    let result = extract_tree_sitter(
        "test.ts",
        "function run() { const local: Box<Item> = build(); }",
        &CallableFixture::default(),
    );
    assert_eq!(result.nodes.len(), 2);
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .collect();
    assert_eq!(
        refs.iter()
            .map(|r| r.reference_name.as_str())
            .collect::<Vec<_>>(),
        ["Box", "Item"]
    );
    assert!(refs
        .iter()
        .all(|r| r.from_node_id == named(&result, "run").id));
}
