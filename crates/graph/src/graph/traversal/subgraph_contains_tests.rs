// codechi:test zit
//! `Subgraph::contains`.

use ::shared::NodeKind;
use crate::graph::test_support::t_node;
use crate::graph::traversal::Subgraph;

#[test]
fn contains_answers_by_id() {
    let mut sub = Subgraph::default();
    sub.insert(t_node("A", NodeKind::Function));
    assert!(sub.contains("A") && !sub.contains("B"));
}
