#[path = "../../graph/tests/support/fixture.rs"]
mod fixture;
#[path = "../../graph/tests/support/rows.rs"]
mod support;

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use fixture::graph_fixture;
use graph_reader::InMemoryGraph;
use graph_traversal::GraphTraverser;
use graph_traversal::TraversalDirection;
use graph_traversal::TraversalOptions;
use support::edge;
use support::t_node;

fn opts(max_depth: Option<u32>, direction: TraversalDirection) -> TraversalOptions {
    TraversalOptions { max_depth, direction, ..TraversalOptions::default() }
}

#[test]
fn keeps_every_parallel_edge_to_the_same_target_1090() {
    let g = InMemoryGraph::new(
        vec![t_node("A", K::Function), t_node("B", K::Function)],
        vec![edge("A", "B", E::Calls, Some(1)), edge("A", "B", E::References, Some(2))],
        vec![],
    );
    let sub = GraphTraverser::new(&g).traverse_bfs("A", &TraversalOptions::default());
    let mut kinds: Vec<&str> =
        sub.edges.iter().filter(|e| e.source == "A" && e.target == "B").map(|e| e.kind.as_str()).collect();
    kinds.sort();
    assert_eq!(kinds, ["calls", "references"]);
    assert!(sub.contains("B"));
}

#[test]
fn does_not_overshoot_the_limit_on_a_high_degree_node_1087() {
    let names = ["B", "C", "D", "E", "F"];
    let mut nodes = vec![t_node("A", K::Function)];
    nodes.extend(names.iter().map(|n| t_node(n, K::Function)));
    let edges = names.iter().map(|n| edge("A", n, E::Calls, None)).collect();
    let g = InMemoryGraph::new(nodes, edges, vec![]);
    let o = TraversalOptions { limit: 3, ..TraversalOptions::default() };
    assert!(GraphTraverser::new(&g).traverse_bfs("A", &o).len() <= 3);
}

#[test]
fn both_directions_record_each_edge_once() {
    let g = InMemoryGraph::new(
        vec![t_node("A", K::Function), t_node("B", K::Function)],
        vec![edge("A", "B", E::Calls, Some(1)), edge("B", "A", E::Calls, Some(2))],
        vec![],
    );
    let sub = GraphTraverser::new(&g).traverse_bfs("A", &opts(None, TraversalDirection::Both));
    assert_eq!(sub.edges.len(), 2);
}

#[test]
fn goes_deep_before_wide() {
    let g = InMemoryGraph::new(
        ["A", "B", "C", "D"].iter().map(|n| t_node(n, K::Function)).collect(),
        vec![edge("A", "B", E::Calls, None), edge("A", "D", E::Calls, None), edge("B", "C", E::Calls, None)],
        vec![],
    );
    let sub = GraphTraverser::new(&g).traverse_dfs("A", &TraversalOptions::default());
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["A", "B", "C", "D"]);
    assert_eq!(sub.edges.len(), 3);
    let shallow =
        GraphTraverser::new(&g).traverse_dfs("A", &TraversalOptions { max_depth: Some(1), ..Default::default() });
    assert_eq!(shallow.len(), 3);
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
        vec![t_node("P", K::Class), t_node("M", K::Method), t_node("Q", K::Function)],
        vec![edge("P", "M", E::Contains, None), edge("Q", "M", E::Calls, Some(1)), edge("Q", "P", E::Calls, Some(2))],
        vec![],
    );
    let sub = GraphTraverser::new(&g).get_impact_radius("P", 2);
    assert!(sub.contains("Q"));
    assert!(sub.edges.iter().any(|e| e.source == "Q" && e.target == "M" && e.kind == E::Calls));
    assert!(sub.edges.iter().any(|e| e.source == "Q" && e.target == "P" && e.kind == E::Calls));
}

#[test]
fn finds_a_dependent_within_the_depth_when_a_longer_path_comes_first_1974() {
    let g = InMemoryGraph::new(
        ["t", "a", "b", "c"].iter().map(|n| t_node(n, K::Function)).collect(),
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
    let mut keys: Vec<String> = sub.edges.iter().map(|e| format!("{}>{}:{:?}", e.source, e.target, e.line)).collect();
    let total = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), total);
}
