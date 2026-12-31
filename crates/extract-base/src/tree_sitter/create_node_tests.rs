// codechi:test zit
use super::{test_support::*, NodeExtra};
use ::shared::NodeKind;

#[test]
fn empty_names_never_create_nodes_or_contains_edges() {
    with_context("fn f() {}", &Config::default(), |ctx, root| {
        assert!(ctx
            .create_node(
                NodeKind::Function,
                "",
                root.named_child(0).unwrap(),
                NodeExtra::default()
            )
            .is_none());
        assert_eq!(ctx.result.nodes.len(), 1);
        assert!(ctx.result.edges.is_empty());
    });
}
#[test]
fn first_identity_is_legacy_and_later_same_line_positions_use_columns() {
    let result = run("fn f() {} fn f() {}", &Config::default());
    let functions: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Function)
        .collect();
    assert_eq!(
        functions[0].id,
        ::kernel::ids::node_id("src/test.rs", "function", "f", 1)
    );
    assert_eq!(functions[1].id, format!("{}:10", functions[0].id));
    assert!(result.edges.iter().all(|e| e.line.is_none()
        && e.column.is_none()
        && e.metadata.is_none()
        && e.provenance.is_none()));
}
