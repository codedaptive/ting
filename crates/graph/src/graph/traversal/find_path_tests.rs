// codechi:test rit
//! `find_path`: graph.test.ts `findPath()` and "findPath enqueue-once (#1359)".

use ::shared::Edge;
use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::graph_fixture;
use crate::graph::test_support::t_node;
use crate::graph::traversal::GraphTraverser;

/// The fork's `seed`: nodes in graph.ts, each edge on line `i + 1`.
fn seed(ids: &[&str], edges: Vec<Edge>) -> InMemoryGraph {
    let nodes = ids
        .iter()
        .map(|id| {
            let mut n = t_node(id, K::Function);
            n.file_path = "graph.ts".into();
            n
        })
        .collect();
    let edges = edges
        .into_iter()
        .enumerate()
        .map(|(i, mut e)| {
            e.line = Some(i as u32 + 1);
            e
        })
        .collect();
    InMemoryGraph::new(nodes, edges, vec![])
}

fn path_ids(g: &InMemoryGraph, from: &str, to: &str, kinds: &[E]) -> Option<Vec<String>> {
    GraphTraverser::new(g)
        .find_path(from, to, kinds)
        .map(|p| p.into_iter().map(|s| s.node.id).collect())
}

#[test]
fn missing_nodes_have_no_path() {
    let g = graph_fixture();
    assert!(GraphTraverser::new(&g)
        .find_path("non-existent-1", "non-existent-2", &[])
        .is_none());
}

#[test]
fn finds_the_shortest_path_through_a_dense_fan_in() {
    let a: Vec<String> = (0..16).map(|i| format!("a{i}")).collect();
    let b: Vec<String> = (0..16).map(|i| format!("b{i}")).collect();
    let mut ids = vec!["start"];
    ids.extend(a.iter().map(String::as_str));
    ids.extend(b.iter().map(String::as_str));
    ids.push("end");
    let mut edges = Vec::new();
    for x in &a {
        edges.push(edge("start", x, E::Calls, None));
        for y in &b {
            edges.push(edge(x, y, E::Calls, None));
        }
    }
    for y in &b {
        edges.push(edge(y, "end", E::Calls, None));
    }
    let g = seed(&ids, edges);
    let path = GraphTraverser::new(&g)
        .find_path("start", "end", &[E::Calls])
        .unwrap();
    let got: Vec<&str> = path.iter().map(|s| s.node.id.as_str()).collect();
    assert_eq!(got, ["start", "a0", "b0", "end"]);
    assert!(path[1..]
        .iter()
        .all(|s| s.edge.as_ref().map(|e| e.kind) == Some(E::Calls)));
    assert!(path[0].edge.is_none());
}

#[test]
fn keeps_shortest_paths_and_filters_with_cycles_and_parallel_edges() {
    let g = seed(
        &["start", "a", "b", "end", "isolated"],
        vec![
            edge("start", "start", E::Calls, None),
            edge("start", "a", E::Calls, None),
            edge("start", "a", E::Calls, Some(99)),
            edge("a", "start", E::Calls, None),
            edge("a", "b", E::Calls, None),
            edge("b", "end", E::Calls, None),
            edge("start", "end", E::References, None),
        ],
    );
    let path = GraphTraverser::new(&g)
        .find_path("start", "end", &[E::Calls])
        .unwrap();
    let got: Vec<&str> = path.iter().map(|s| s.node.id.as_str()).collect();
    assert_eq!(got, ["start", "a", "b", "end"]);
    assert_eq!(path[1].edge.as_ref().and_then(|e| e.line), Some(2));
    assert_eq!(path_ids(&g, "start", "end", &[]).unwrap(), ["start", "end"]);
    assert_eq!(path_ids(&g, "start", "start", &[]).unwrap(), ["start"]);
    assert!(path_ids(&g, "start", "isolated", &[]).is_none());
    assert!(path_ids(&g, "missing", "end", &[]).is_none());
    assert!(path_ids(&g, "start", "missing", &[]).is_none());
    assert!(path_ids(&g, "missing", "missing", &[]).is_none());
    assert!(path_ids(&g, "start", "end", &[E::Imports]).is_none());
}
