// codechi:test zit
//! `traverse_dfs`: the #1088 limit regression and depth-first order.

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::t_node;
use crate::graph::traversal::GraphTraverser;
use crate::graph::traversal::TraversalOptions;

#[test]
fn does_not_overshoot_the_limit_on_a_high_degree_node_1088() {
    let names = ["B", "C", "D", "E", "F"];
    let mut nodes = vec![t_node("A", K::Function)];
    nodes.extend(names.iter().map(|n| t_node(n, K::Function)));
    let edges = names.iter().map(|n| edge("A", n, E::Calls, None)).collect();
    let g = InMemoryGraph::new(nodes, edges, vec![]);
    let o = TraversalOptions {
        limit: 2,
        ..TraversalOptions::default()
    };
    assert!(GraphTraverser::new(&g).traverse_dfs("A", &o).len() <= 2);
}

#[test]
fn goes_deep_before_wide() {
    let g = InMemoryGraph::new(
        ["A", "B", "C", "D"]
            .iter()
            .map(|n| t_node(n, K::Function))
            .collect(),
        vec![
            edge("A", "B", E::Calls, None),
            edge("A", "D", E::Calls, None),
            edge("B", "C", E::Calls, None),
        ],
        vec![],
    );
    let sub = GraphTraverser::new(&g).traverse_dfs("A", &TraversalOptions::default());
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["A", "B", "C", "D"]);
    assert_eq!(sub.edges.len(), 3);
    let shallow = GraphTraverser::new(&g).traverse_dfs(
        "A",
        &TraversalOptions {
            max_depth: Some(1),
            ..Default::default()
        },
    );
    assert_eq!(shallow.len(), 3);
}
