// codechi:test zit
//! `get_callers`: graph.test.ts callers, #774, #1086 and #1974.

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::graph_fixture;
use crate::graph::test_support::t_node;
use crate::graph::traversal::GraphTraverser;

#[test]
fn gets_the_callers_of_a_function() {
    let g = graph_fixture();
    let callers = GraphTraverser::new(&g).get_callers("fn:formatValue", 1);
    let ids: Vec<&str> = callers.iter().map(|c| c.node.id.as_str()).collect();
    assert_eq!(ids, ["fn:processValue"]);
}

#[test]
fn class_instantiation_is_a_caller_774() {
    let g = graph_fixture();
    let names: Vec<String> = GraphTraverser::new(&g)
        .get_callers("class:DerivedClass", 1)
        .into_iter()
        .map(|c| c.node.name)
        .collect();
    assert!(names.contains(&"main".to_string()));
}

#[test]
fn each_caller_once_when_reached_by_several_edges_1086() {
    let g = InMemoryGraph::new(
        vec![t_node("X", K::Function), t_node("Y", K::Function)],
        vec![
            edge("Y", "X", E::Calls, Some(1)),
            edge("Y", "X", E::Calls, Some(2)),
            edge("Y", "X", E::References, Some(3)),
        ],
        vec![],
    );
    let ids: Vec<String> = GraphTraverser::new(&g)
        .get_callers("X", 1)
        .into_iter()
        .map(|c| c.node.id)
        .collect();
    assert_eq!(ids, ["Y"]);
}

#[test]
fn every_caller_within_n_hops_each_once_1974() {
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
    let ids: Vec<String> = GraphTraverser::new(&g)
        .get_callers("t", 2)
        .into_iter()
        .map(|c| c.node.id)
        .collect();
    // Order is the walk's: a (depth 1), b through a at depth 2, then b again directly, which reaches c.
    assert_eq!(ids, ["a", "b", "c"]);
}

#[test]
fn contains_is_not_a_caller() {
    let g = graph_fixture();
    assert!(GraphTraverser::new(&g).get_callers("fn:main", 1).is_empty());
}
