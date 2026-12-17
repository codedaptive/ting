
use ::shared_model::Edge;
use ::shared_model::EdgeKind as E;
use ::shared_model::NodeKind as K;
use graph_reader::contracts::fixture::graph_fixture;
use graph_memory::InMemoryGraph;
use graph_traversal::GraphTraverser;
use graph_reader::contracts::rows::edge;
use graph_reader::contracts::rows::t_node;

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
    GraphTraverser::new(g).find_path(from, to, kinds).map(|p| p.into_iter().map(|s| s.node.id).collect())
}

#[test]
fn missing_nodes_have_no_path() {
    let g = graph_fixture(graph_memory::InMemoryGraph::new);
    assert!(GraphTraverser::new(&g).find_path("non-existent-1", "non-existent-2", &[]).is_none());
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
    let path = GraphTraverser::new(&g).find_path("start", "end", &[E::Calls]).unwrap();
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

#[test]
fn returns_subtypes_and_implementors_not_only_ancestors_2833() {
    let g = graph_fixture(graph_memory::InMemoryGraph::new);
    let t = GraphTraverser::new(&g);
    let from_base = t.get_type_hierarchy("class:BaseClass");
    assert!(from_base.contains("class:DerivedClass"));
    assert!(from_base
        .edges
        .iter()
        .any(|e| e.source == "class:DerivedClass" && e.target == "class:BaseClass" && e.kind == E::Extends));
    let from_iface = t.get_type_hierarchy("iface:Printable");
    assert!(from_iface.contains("class:DerivedClass"));
    assert!(from_iface.edges.iter().any(|e| e.target == "iface:Printable" && e.kind == E::Implements));
}

#[test]
fn holds_the_focus_its_callers_and_its_callees() {
    let g = graph_fixture(graph_memory::InMemoryGraph::new);
    let sub = GraphTraverser::new(&g).get_call_graph("fn:processValue", 2);
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["fn:processValue", "fn:main", "fn:formatValue"]);
    assert_eq!(sub.edges.len(), 2);
    assert_eq!(sub.roots, ["fn:processValue"]);
}
