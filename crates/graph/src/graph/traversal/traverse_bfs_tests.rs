// codechi:test rit
//! `traverse_bfs`: graph.test.ts `traverse()` and the #1087 / #1090 regressions.

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::graph_fixture;
use crate::graph::test_support::t_node;
use crate::graph::traversal::GraphTraverser;
use crate::graph::traversal::TraversalDirection;
use crate::graph::traversal::TraversalOptions;

fn opts(max_depth: Option<u32>, direction: TraversalDirection) -> TraversalOptions {
    TraversalOptions {
        max_depth,
        direction,
        ..TraversalOptions::default()
    }
}

#[test]
fn traverses_from_a_starting_node() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g)
        .traverse_bfs("fn:main", &opts(Some(2), TraversalDirection::Outgoing));
    assert!(sub.len() > 0);
    assert_eq!(sub.roots, ["fn:main"]);
    // Level by level: the start, its edges (calls before the rest, each by kind text then target), then each
    // of those nodes' edges in queue order; DerivedClass gives its members (contains first), then its supertypes.
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "fn:main",
            "fn:doubleValue",
            "fn:processValue",
            "method:BaseClass.getValue",
            "method:DerivedClass.print",
            "class:DerivedClass",
            "fn:formatValue",
            "method:DerivedClass.getName",
            "method:DerivedClass.constructor",
            "prop:DerivedClass.name",
            "class:BaseClass",
            "iface:Printable"
        ]
    );
}

#[test]
fn respects_max_depth() {
    let g = graph_fixture();
    let t = GraphTraverser::new(&g);
    let shallow = t.traverse_bfs("fn:main", &opts(Some(1), TraversalDirection::Outgoing));
    let deep = t.traverse_bfs("fn:main", &opts(Some(3), TraversalDirection::Outgoing));
    assert!(deep.len() >= shallow.len());
    assert_eq!(shallow.len(), 6);
}

#[test]
fn supports_the_incoming_direction() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).traverse_bfs(
        "fn:formatValue",
        &opts(Some(2), TraversalDirection::Incoming),
    );
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(
        ids,
        ["fn:formatValue", "file:utils", "fn:processValue", "fn:main"]
    );
}

#[test]
fn a_missing_start_is_an_empty_subgraph() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).traverse_bfs("missing", &TraversalOptions::default());
    assert!(sub.is_empty() && sub.edges.is_empty() && sub.roots.is_empty());
}

#[test]
fn keeps_every_parallel_edge_to_the_same_target_1090() {
    let g = InMemoryGraph::new(
        vec![t_node("A", K::Function), t_node("B", K::Function)],
        vec![
            edge("A", "B", E::Calls, Some(1)),
            edge("A", "B", E::References, Some(2)),
        ],
        vec![],
    );
    let sub = GraphTraverser::new(&g).traverse_bfs("A", &TraversalOptions::default());
    let mut kinds: Vec<&str> = sub
        .edges
        .iter()
        .filter(|e| e.source == "A" && e.target == "B")
        .map(|e| e.kind.as_str())
        .collect();
    kinds.sort();
    assert_eq!(kinds, ["calls", "references"]);
    assert!(sub.contains("B"));
}

#[test]
fn keeps_two_same_kind_edges_on_different_lines_1090() {
    let g = InMemoryGraph::new(
        vec![t_node("A", K::Function), t_node("B", K::Function)],
        vec![
            edge("A", "B", E::Calls, Some(3)),
            edge("A", "B", E::Calls, Some(7)),
        ],
        vec![],
    );
    let sub = GraphTraverser::new(&g).traverse_bfs("A", &TraversalOptions::default());
    assert_eq!(
        sub.edges
            .iter()
            .filter(|e| e.source == "A" && e.target == "B")
            .count(),
        2
    );
}

#[test]
fn does_not_overshoot_the_limit_on_a_high_degree_node_1087() {
    let names = ["B", "C", "D", "E", "F"];
    let mut nodes = vec![t_node("A", K::Function)];
    nodes.extend(names.iter().map(|n| t_node(n, K::Function)));
    let edges = names.iter().map(|n| edge("A", n, E::Calls, None)).collect();
    let g = InMemoryGraph::new(nodes, edges, vec![]);
    let o = TraversalOptions {
        limit: 3,
        ..TraversalOptions::default()
    };
    assert!(GraphTraverser::new(&g).traverse_bfs("A", &o).len() <= 3);
}

#[test]
fn both_directions_record_each_edge_once() {
    let g = InMemoryGraph::new(
        vec![t_node("A", K::Function), t_node("B", K::Function)],
        vec![
            edge("A", "B", E::Calls, Some(1)),
            edge("B", "A", E::Calls, Some(2)),
        ],
        vec![],
    );
    let sub = GraphTraverser::new(&g).traverse_bfs("A", &opts(None, TraversalDirection::Both));
    assert_eq!(sub.edges.len(), 2);
}
