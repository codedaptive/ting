// codechi:test zit
//! `Subgraph::nodes`.

use ::shared::NodeKind;
use crate::graph::test_support::t_node;
use crate::graph::traversal::Subgraph;

#[test]
fn nodes_lists_in_collection_order() {
    let mut sub = Subgraph::default();
    sub.insert(t_node("B", NodeKind::Function));
    sub.insert(t_node("A", NodeKind::Function));
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["B", "A"]);
}
