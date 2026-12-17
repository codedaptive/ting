// codechi:test zit
//! `get_callees`: graph.test.ts callees, #774, #1086 and #1974.

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::graph_fixture;
use crate::graph::test_support::t_node;
use crate::graph::traversal::GraphTraverser;

#[test]
fn gets_the_callees_of_a_function_in_edge_order() {
    let g = graph_fixture();
    let ids: Vec<String> = GraphTraverser::new(&g)
        .get_callees("fn:main", 1)
        .into_iter()
        .map(|c| c.node.id)
        .collect();
    // calls (by target id) before instantiates.
    assert_eq!(
        ids,
        [
            "fn:doubleValue",
            "fn:processValue",
            "method:BaseClass.getValue",
            "method:DerivedClass.print",
            "class:DerivedClass"
        ]
    );
}

#[test]
fn the_instantiated_class_is_a_callee_774() {
    let g = graph_fixture();
    let names: Vec<String> = GraphTraverser::new(&g)
        .get_callees("fn:main", 1)
        .into_iter()
        .map(|c| c.node.name)
        .collect();
    assert!(names.contains(&"DerivedClass".to_string()));
}

#[test]
fn each_callee_once_when_reached_by_several_edges_1086() {
    let g = InMemoryGraph::new(
        vec![t_node("X", K::Function), t_node("Y", K::Function)],
        vec![
            edge("X", "Y", E::Calls, Some(1)),
            edge("X", "Y", E::Calls, Some(2)),
        ],
        vec![],
    );
    let ids: Vec<String> = GraphTraverser::new(&g)
        .get_callees("X", 1)
        .into_iter()
        .map(|c| c.node.id)
        .collect();
    assert_eq!(ids, ["Y"]);
}

#[test]
fn every_callee_within_n_hops_each_once_1974() {
    let g = InMemoryGraph::new(
        ["t", "a", "b", "c"]
            .iter()
            .map(|n| t_node(n, K::Function))
            .collect(),
        vec![
            edge("t", "a", E::Calls, Some(1)),
            edge("a", "b", E::Calls, Some(2)),
            edge("t", "b", E::Calls, Some(3)),
            edge("b", "c", E::Calls, Some(4)),
        ],
        vec![],
    );
    let mut ids: Vec<String> = GraphTraverser::new(&g)
        .get_callees("t", 2)
        .into_iter()
        .map(|c| c.node.id)
        .collect();
    ids.sort();
    assert_eq!(ids, ["a", "b", "c"]);
}
