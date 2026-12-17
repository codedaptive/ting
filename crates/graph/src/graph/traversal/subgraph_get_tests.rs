// codechi:test zit
//! `Subgraph::get`.

use ::shared::NodeKind;
use crate::graph::test_support::t_node;
use crate::graph::traversal::Subgraph;

#[test]
fn get_finds_a_collected_node_only() {
    let mut sub = Subgraph::default();
    sub.insert(t_node("A", NodeKind::Function));
    assert_eq!(sub.get("A").map(|n| n.id.as_str()), Some("A"));
    assert!(sub.get("B").is_none());
}
