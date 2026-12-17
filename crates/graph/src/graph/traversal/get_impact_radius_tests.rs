// codechi:test zit
//! `get_impact_radius`: graph.test.ts impact, #536, #1089 and #1974.

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::graph_fixture;
use crate::graph::test_support::t_node;
use crate::graph::traversal::GraphTraverser;

#[test]
fn calculates_the_impact_radius() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).get_impact_radius("fn:formatValue", 3);
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["fn:formatValue", "fn:processValue", "fn:main"]);
}

#[test]
fn does_not_climb_the_contains_edge_to_sibling_members_536() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).get_impact_radius("method:DerivedClass.getName", 3);
    assert!(!sub.contains("class:DerivedClass"));
    assert!(sub.contains("method:DerivedClass.print") && sub.contains("fn:main"));
}

#[test]
fn keeps_a_direct_edge_into_a_node_collected_by_another_path_1089() {
    let g = InMemoryGraph::new(
        vec![
            t_node("P", K::Class),
            t_node("M", K::Method),
            t_node("Q", K::Function),
        ],
        vec![
            edge("P", "M", E::Contains, None),
            edge("Q", "M", E::Calls, Some(1)),
            edge("Q", "P", E::Calls, Some(2)),
        ],
        vec![],
    );
    let sub = GraphTraverser::new(&g).get_impact_radius("P", 2);
    assert!(sub.contains("Q"));
    assert!(sub
        .edges
        .iter()
        .any(|e| e.source == "Q" && e.target == "M" && e.kind == E::Calls));
    assert!(sub
        .edges
        .iter()
        .any(|e| e.source == "Q" && e.target == "P" && e.kind == E::Calls));
}

#[test]
fn finds_a_dependent_within_the_depth_when_a_longer_path_comes_first_1974() {
    let g = InMemoryGraph::new(
        ["t", "a", "b", "c"]
            .iter()
            .map(|n| t_node(n, K::Function))
            .collect(),
        vec![
            edge("a", "t", E::Calls, Some(1)),
            edge("b", "a", E::Calls, Some(2)),
            edge("b", "t", E::Calls, Some(3)),
            edge("c", "b", E::Calls, Some(4)),
        ],
        vec![],
    );
    let sub = GraphTraverser::new(&g).get_impact_radius("t", 2);
    let mut ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    ids.sort();
    assert_eq!(ids, ["a", "b", "c", "t"]);
    assert!(sub.edges.iter().any(|e| e.source == "c" && e.target == "b"));
    let mut keys: Vec<String> = sub
        .edges
        .iter()
        .map(|e| format!("{}>{}:{:?}", e.source, e.target, e.line))
        .collect();
    let total = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), total);
}
