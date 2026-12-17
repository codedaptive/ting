// codechi:test zit
//! `Subgraph::insert` keeps insertion order, as a JavaScript `Map` does.

use ::shared::NodeKind;
use crate::graph::test_support::t_node;
use crate::graph::traversal::Subgraph;

#[test]
fn reinserting_keeps_the_position_and_replaces_the_value() {
    let mut sub = Subgraph::default();
    sub.insert(t_node("A", NodeKind::Function));
    sub.insert(t_node("B", NodeKind::Function));
    let mut again = t_node("A", NodeKind::Function);
    again.name = "renamed".into();
    sub.insert(again);
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["A", "B"]);
    assert_eq!(sub.get("A").map(|n| n.name.as_str()), Some("renamed"));
    assert!(sub.contains("B") && !sub.contains("C"));
    assert_eq!(sub.len(), 2);
}
