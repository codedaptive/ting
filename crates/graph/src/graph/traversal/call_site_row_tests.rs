// codechi:test zit
use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::test_support::edge;
use crate::graph::test_support::t_node;
use crate::graph::traversal::CallSiteRow;

#[test]
fn call_site_row_keeps_its_fields_and_clones_equally() {
    let node = t_node("f", K::Function);
    let edges = vec![edge("f", "f", E::Calls, Some(9)), edge("f", "f", E::Calls, Some(2))];
    let row = CallSiteRow { node: node.clone(), edges: edges.clone(), recursive: true };

    assert_eq!(row.node, node);
    assert_eq!(row.edges, edges);
    assert!(row.recursive);
    assert_eq!(row.clone(), row);
}

#[test]
fn call_site_row_equality_includes_recursion_and_edge_order() {
    let row = CallSiteRow {
        node: t_node("f", K::Function),
        edges: vec![edge("f", "f", E::Calls, Some(9)), edge("f", "f", E::Calls, Some(2))],
        recursive: true,
    };

    assert_ne!(row, CallSiteRow { recursive: false, ..row.clone() });
    let mut reordered = row.clone();
    reordered.edges.reverse();
    assert_ne!(row, reordered);
}
