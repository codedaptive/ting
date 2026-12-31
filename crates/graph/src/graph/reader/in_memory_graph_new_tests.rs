// codechi:test zit
//! `InMemoryGraph::new`: unique edges as the fork's index keeps them, a later node replacing an earlier one.

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::GraphReader;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::t_node;

#[test]
fn duplicate_edges_are_dropped_like_the_unique_index() {
    let g = InMemoryGraph::new(
        vec![],
        vec![
            edge("A", "B", E::Calls, Some(1)),
            edge("A", "B", E::Calls, Some(1)),
            edge("A", "B", E::Calls, Some(2)),
        ],
        vec![],
    );
    assert_eq!(g.edge_count(), 2);
}

#[test]
fn a_later_node_with_the_same_id_replaces_the_earlier() {
    let mut renamed = t_node("A", K::Function);
    renamed.name = "renamed".into();
    let g = InMemoryGraph::new(vec![t_node("A", K::Function), renamed], vec![], vec![]);
    assert_eq!(g.node_count(), 1);
    assert_eq!(g.node_by_id("A").unwrap().name, "renamed");
}
