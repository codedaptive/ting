// codechi:test zit
//! `Subgraph::len`.

use ::shared::NodeKind;
use crate::graph::test_support::t_node;
use crate::graph::traversal::Subgraph;

#[test]
fn len_counts_each_id_once() {
    let mut sub = Subgraph::default();
    sub.insert(t_node("A", NodeKind::Function));
    sub.insert(t_node("A", NodeKind::Function));
    assert_eq!(sub.len(), 1);
}
