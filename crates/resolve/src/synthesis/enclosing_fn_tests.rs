// codechi:test rit
//! Innermost function-kind attribution (fork 4fdda779, synth-utils.ts:enclosingFn).

use super::enclosing_fn;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn span(id: &str, kind: NodeKind, start: u32, end: u32) -> Node {
    Node {
        end_line: end,
        ..node(id, kind, id, id, "a.swift", Language::Swift, start)
    }
}

#[test]
fn only_methods_functions_and_components_enclose_call_sites() {
    let nodes = [
        span("owner", NodeKind::Class, 1, 20),
        span("outer", NodeKind::Method, 2, 10),
        span("inner", NodeKind::Function, 4, 6),
        span("view", NodeKind::Component, 12, 14),
        span("value", NodeKind::Variable, 15, 15),
    ];
    assert_eq!(
        enclosing_fn(&nodes, 4).map(|n| n.id.as_str()),
        Some("inner")
    );
    assert_eq!(
        enclosing_fn(&nodes, 6).map(|n| n.id.as_str()),
        Some("inner")
    );
    assert_eq!(
        enclosing_fn(&nodes, 8).map(|n| n.id.as_str()),
        Some("outer")
    );
    assert_eq!(
        enclosing_fn(&nodes, 13).map(|n| n.id.as_str()),
        Some("view")
    );
    assert!(enclosing_fn(&nodes, 1).is_none());
    assert!(enclosing_fn(&nodes, 15).is_none());
    assert!(enclosing_fn(&nodes, 21).is_none());
}

#[test]
fn equal_starts_choose_the_last_node_even_if_it_ends_later() {
    let mut nodes = [
        span("first", NodeKind::Method, 3, 5),
        span("second", NodeKind::Function, 3, 9),
    ];
    assert_eq!(
        enclosing_fn(&nodes, 4).map(|n| n.id.as_str()),
        Some("second")
    );
    nodes.reverse();
    assert_eq!(
        enclosing_fn(&nodes, 4).map(|n| n.id.as_str()),
        Some("first")
    );
}

#[test]
fn a_single_line_function_contains_only_its_line() {
    let nodes = [span("one", NodeKind::Function, 4, 4)];
    assert!(enclosing_fn(&nodes, 3).is_none());
    assert_eq!(enclosing_fn(&nodes, 4).map(|n| n.id.as_str()), Some("one"));
    assert!(enclosing_fn(&nodes, 5).is_none());
    assert!(enclosing_fn(&[], 4).is_none());
}
