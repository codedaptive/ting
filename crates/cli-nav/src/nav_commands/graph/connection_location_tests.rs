// codechi:test rit
use super::connection_location::connection_location;
use ::shared::Edge;
use ::shared::Node;
use serde_json::json;

fn node(line: u32) -> Node {
    serde_json::from_value(json!({"id":"a", "name":"a", "kind":"function", "qualifiedName":"a", "filePath":"a.ts", "language":"typescript", "startLine":line, "endLine":line, "startColumn":0, "endColumn":0, "updatedAt":0})).unwrap()
}

fn edge(line: u32) -> Edge {
    serde_json::from_value(json!({"source":"a", "target":"a", "kind":"calls", "line":line})).unwrap()
}

#[test]
fn rit_callers_use_sorted_sites_and_cap_at_ten() {
    let edges: Vec<Edge> = (1..=12).rev().map(edge).collect();
    assert_eq!(connection_location("callers", &edges, &node(99)), ":1, 2, 3, 4, 5, 6, 7, 8, 9, 10, +2 more");
}

#[test]
fn rit_callers_fall_back_to_nonzero_declaration() {
    assert_eq!(connection_location("callers", &[edge(0)], &node(7)), ":7");
    assert_eq!(connection_location("callers", &[], &node(0)), "");
}

#[test]
fn callees_use_declaration_even_with_sites() {
    assert_eq!(connection_location("callees", &[edge(9)], &node(7)), ":7");
    assert_eq!(connection_location("callees", &[edge(9)], &node(0)), "");
}
