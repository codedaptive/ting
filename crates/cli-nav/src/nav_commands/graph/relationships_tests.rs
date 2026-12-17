// codechi:test rit
//! The fork's `relationships` (`codegraph.ts:2478-2480`): the distinct kinds of the edges whose listed end (the
//! source for callers, the target for callees) is the node, in first-seen order.

use super::relationships;
use ::shared::Edge;
use ::shared::EdgeKind;
use serde_json::json;

fn edge(source: &str, target: &str, kind: &str) -> Edge {
    serde_json::from_value(json!({"source": source, "target": target, "kind": kind})).unwrap()
}

fn edges() -> Vec<Edge> {
    vec![
        edge("a", "t", "references"),
        edge("b", "t", "calls"),
        edge("a", "t", "calls"),
        edge("a", "u", "references"),
        edge("t", "a", "imports"),
    ]
}

#[test]
fn callers_read_the_source_end_in_first_seen_order_once_each() {
    let edges = edges();
    assert_eq!(relationships("callers", &edges, "a"), vec![&EdgeKind::References, &EdgeKind::Calls]);
    assert_eq!(relationships("callers", &edges, "b"), vec![&EdgeKind::Calls]);
    assert!(relationships("callers", &edges, "u").is_empty());
}

#[test]
fn callees_read_the_target_end() {
    let edges = edges();
    assert_eq!(relationships("callees", &edges, "t"), vec![&EdgeKind::References, &EdgeKind::Calls]);
    assert_eq!(relationships("callees", &edges, "a"), vec![&EdgeKind::Imports]);
    assert!(relationships("callees", &edges, "b").is_empty());
}
