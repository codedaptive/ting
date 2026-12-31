// codechi:test zit
//! `get_call_graph`: graph.test.ts `getCallGraph()`.

use crate::graph::test_support::graph_fixture;
use crate::graph::traversal::GraphTraverser;

#[test]
fn holds_the_focus_its_callers_and_its_callees() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).get_call_graph("fn:processValue", 2);
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["fn:processValue", "fn:main", "fn:formatValue"]);
    assert_eq!(sub.edges.len(), 2);
    assert_eq!(sub.roots, ["fn:processValue"]);
}

#[test]
fn a_missing_node_is_an_empty_subgraph() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).get_call_graph("missing", 2);
    assert!(sub.is_empty() && sub.roots.is_empty());
}
