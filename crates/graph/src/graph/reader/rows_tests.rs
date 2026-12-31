// codechi:test rit
//! Cross-file paths follow node order and stable kind order.

use ::shared::Edge;
use ::shared::EdgeKind as E;
use ::shared::Language;
use ::shared::NodeKind as K;
use crate::graph::test_support::{edge, file, node};

use super::in_memory_graph::InMemoryGraph;
use super::rows::cross_file_paths;

fn graph(edges: Vec<Edge>) -> InMemoryGraph {
    let rs = Language::Rust;
    InMemoryGraph::new(
        vec![
            node("a1", K::Function, "a1", "a1", "a.rs", rs, 1),
            node("b1", K::Function, "b1", "b1", "b.rs", rs, 1),
            node("c1", K::Function, "c1", "c1", "c.rs", rs, 1),
            node("z1", K::Function, "z1", "z1", "z.rs", rs, 1),
        ],
        edges,
        vec![file("a.rs", rs), file("b.rs", rs), file("c.rs", rs), file("z.rs", rs)],
    )
}

#[test]
fn outgoing_same_kind_preserves_insertion_order() {
    let graph = graph(vec![
        edge("a1", "z1", E::Calls, None),
        edge("a1", "b1", E::Calls, None),
    ]);
    assert_eq!(cross_file_paths(&graph, "a.rs", true), ["z.rs", "b.rs"]);
}

#[test]
fn outgoing_sorts_kinds_but_preserves_order_within_kind() {
    let graph = graph(vec![
        edge("a1", "c1", E::References, None),
        edge("a1", "z1", E::Calls, None),
        edge("a1", "b1", E::Calls, None),
    ]);
    assert_eq!(cross_file_paths(&graph, "a.rs", true), ["z.rs", "b.rs", "c.rs"]);
}

#[test]
fn incoming_same_kind_preserves_insertion_order() {
    let graph = graph(vec![
        edge("z1", "a1", E::Calls, None),
        edge("b1", "a1", E::Calls, None),
    ]);
    assert_eq!(cross_file_paths(&graph, "a.rs", false), ["z.rs", "b.rs"]);
}

#[test]
fn incoming_sorts_kinds_but_preserves_order_within_kind() {
    let graph = graph(vec![
        edge("c1", "a1", E::References, None),
        edge("z1", "a1", E::Calls, None),
        edge("b1", "a1", E::Calls, None),
    ]);
    assert_eq!(cross_file_paths(&graph, "a.rs", false), ["z.rs", "b.rs", "c.rs"]);
}

#[test]
fn outgoing_sorts_kind_by_text_not_declaration_order() {
    let graph = graph(vec![
        edge("a1", "b1", E::Imports, None),
        edge("a1", "c1", E::Extends, None),
    ]);
    assert_eq!(cross_file_paths(&graph, "a.rs", true), ["c.rs", "b.rs"]);
}

#[test]
fn incoming_sorts_kind_by_text_not_declaration_order() {
    let graph = graph(vec![
        edge("b1", "a1", E::Imports, None),
        edge("c1", "a1", E::Extends, None),
    ]);
    assert_eq!(cross_file_paths(&graph, "a.rs", false), ["c.rs", "b.rs"]);
}

#[test]
fn outgoing_nodes_precede_edge_insertion_and_skip_non_cross_file_edges() {
    let rs = Language::Rust;
    let graph = InMemoryGraph::new(
        vec![
            node("late", K::Function, "late", "late", "a.rs", rs, 10),
            node("early", K::Function, "early", "early", "a.rs", rs, 1),
            node("b1", K::Function, "b1", "b1", "b.rs", rs, 1),
            node("c1", K::Function, "c1", "c1", "c.rs", rs, 1),
            node("d1", K::Function, "d1", "d1", "d.rs", rs, 1),
        ],
        vec![
            edge("late", "b1", E::Calls, None),
            edge("early", "c1", E::Calls, None),
            edge("early", "late", E::Calls, None),
            edge("early", "gone", E::Calls, None),
            edge("early", "d1", E::Contains, None),
            edge("late", "c1", E::References, None),
        ],
        vec![file("a.rs", rs), file("b.rs", rs), file("c.rs", rs), file("d.rs", rs)],
    );
    assert_eq!(cross_file_paths(&graph, "a.rs", true), ["c.rs", "b.rs"]);
}

#[test]
fn incoming_nodes_precede_edge_insertion_and_skip_non_cross_file_edges() {
    let rs = Language::Rust;
    let graph = InMemoryGraph::new(
        vec![
            node("late", K::Function, "late", "late", "a.rs", rs, 10),
            node("early", K::Function, "early", "early", "a.rs", rs, 1),
            node("b1", K::Function, "b1", "b1", "b.rs", rs, 1),
            node("c1", K::Function, "c1", "c1", "c.rs", rs, 1),
            node("d1", K::Function, "d1", "d1", "d.rs", rs, 1),
        ],
        vec![
            edge("b1", "late", E::Calls, None),
            edge("c1", "early", E::Calls, None),
            edge("late", "early", E::Calls, None),
            edge("gone", "early", E::Calls, None),
            edge("d1", "early", E::Contains, None),
            edge("c1", "late", E::References, None),
        ],
        vec![file("a.rs", rs), file("b.rs", rs), file("c.rs", rs), file("d.rs", rs)],
    );
    assert_eq!(cross_file_paths(&graph, "a.rs", false), ["c.rs", "b.rs"]);
}

#[test]
fn nodes_at_same_line_are_visited_by_id() {
    let rs = Language::Rust;
    let graph = InMemoryGraph::new(
        vec![
            node("z", K::Function, "z", "z", "a.rs", rs, 1),
            node("a", K::Function, "a", "a", "a.rs", rs, 1),
            node("b1", K::Function, "b1", "b1", "b.rs", rs, 1),
            node("c1", K::Function, "c1", "c1", "c.rs", rs, 1),
        ],
        vec![edge("z", "b1", E::Calls, None), edge("a", "c1", E::Calls, None)],
        vec![file("a.rs", rs), file("b.rs", rs), file("c.rs", rs)],
    );
    assert_eq!(cross_file_paths(&graph, "a.rs", true), ["c.rs", "b.rs"]);
}
