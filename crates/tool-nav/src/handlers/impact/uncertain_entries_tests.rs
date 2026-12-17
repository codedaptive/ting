// codechi:test rit
use super::uncertain_entries::uncertain_entries;
use ::graph::graph::traversal::Subgraph;
use ::shared::{Edge, EdgeKind, Node, NodeKind};
use ::tool_support::handlers::test_graph::{edge, symbol};
use serde_json::{json, Value};

fn node(id: &str, path: &str) -> Node {
    symbol(id, NodeKind::Function, id, path, 1)
}

fn with_meta(source: &str, target: &str, kind: EdgeKind, metadata: Value) -> Edge {
    Edge {
        metadata: metadata.as_object().cloned(),
        ..edge(source, target, kind)
    }
}

/// Name only: bound by exact match from another file.
fn name_only(source: &str, target: &str) -> Edge {
    with_meta(source, target, EdgeKind::Calls, json!({"resolvedBy": "exact-match", "confidence": 0.9}))
}

fn low(source: &str, target: &str) -> Edge {
    with_meta(source, target, EdgeKind::Calls, json!({"confidence": 0.5}))
}

fn radius(root: &str, nodes: Vec<Node>, edges: Vec<Edge>) -> Subgraph {
    let mut sub = Subgraph::default();
    sub.roots = vec![root.to_string()];
    sub.edges = edges;
    for node in nodes {
        sub.insert(node);
    }
    sub
}

#[test]
fn entries_reached_only_through_marked_edges() {
    // (case, radii, the ids expected in the set)
    let cases: Vec<(&str, Vec<Subgraph>, Vec<&str>)> = vec![
        (
            "a direct caller through a name-only edge is marked; its caller through a plain edge is too",
            vec![radius(
                "r",
                vec![node("r", "a.rs"), node("c", "b.rs"), node("d", "b.rs")],
                vec![name_only("c", "r"), edge("d", "c", EdgeKind::Calls)],
            )],
            vec!["c", "d"],
        ),
        (
            "a node with a low-confidence path and a plain path is not marked",
            vec![radius(
                "r",
                vec![node("r", "a.rs"), node("e", "b.rs"), node("g", "b.rs")],
                vec![
                    low("e", "r"),
                    edge("g", "r", EdgeKind::Calls),
                    edge("e", "g", EdgeKind::Calls),
                ],
            )],
            vec![],
        ),
        (
            "a member the root contains is not marked",
            vec![radius(
                "r",
                vec![node("r", "a.rs"), node("m", "a.rs")],
                vec![edge("r", "m", EdgeKind::Contains)],
            )],
            vec![],
        ),
        (
            "an exact-match call from the same file is not marked",
            vec![radius(
                "r",
                vec![node("r", "a.rs"), node("s", "a.rs")],
                vec![with_meta(
                    "s",
                    "r",
                    EdgeKind::Calls,
                    json!({"resolvedBy": "exact-match", "confidence": 0.9}),
                )],
            )],
            vec![],
        ),
        (
            "a node marked in one radius and reached plainly in another is not marked",
            vec![
                radius(
                    "r1",
                    vec![node("r1", "a.rs"), node("x", "b.rs")],
                    vec![name_only("x", "r1")],
                ),
                radius(
                    "r2",
                    vec![node("r2", "a.rs"), node("x", "b.rs")],
                    vec![edge("x", "r2", EdgeKind::Calls)],
                ),
            ],
            vec![],
        ),
    ];
    for (case, radii, expected) in cases {
        let mut got: Vec<String> = uncertain_entries(&radii).into_iter().collect();
        got.sort();
        assert_eq!(got, expected, "{case}");
    }
}
