// codechi:test rit
use super::impact_json::impact_json;
use ::graph::graph::traversal::Subgraph;
use ::shared::{Edge, EdgeKind, Node, NodeKind};
use ::tool_support::handlers::test_graph::{edge, symbol};
use serde_json::{json, Value};

fn node(id: &str, path: &str) -> Node {
    symbol(id, NodeKind::Function, id, path, 1)
}

/// Name only: bound by exact match from another file.
fn name_only(source: &str, target: &str) -> Edge {
    Edge {
        metadata: json!({"resolvedBy": "exact-match", "confidence": 0.9}).as_object().cloned(),
        ..edge(source, target, EdgeKind::Calls)
    }
}

fn at_line(edge: Edge, line: u32) -> Edge {
    Edge { line: Some(line), ..edge }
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

fn head(id: &str, path: &str) -> Value {
    json!({"name": id, "kind": "function", "filePath": path, "startLine": 1, "id": id, "qualifiedName": id,
        "language": "rust"})
}

fn entry(id: &str, path: &str, uncertain: bool) -> Value {
    json!({"id": id, "name": id, "kind": "function", "filePath": path, "startLine": 1, "uncertainPath": uncertain})
}

fn union_entry(id: &str, path: &str, uncertain: bool) -> Value {
    json!({"name": id, "kind": "function", "filePath": path, "startLine": 1, "uncertainPath": uncertain})
}

fn keys(value: &Value) -> Vec<&str> {
    value.as_object().unwrap().keys().map(String::as_str).collect()
}

#[test]
fn the_cli_impact_object_with_marks() {
    // One definition `r` in a.rs: `c` (b.rs) calls it name only, `d` (a.rs) calls it plainly.
    let one = vec![vec![node("r", "a.rs")]];
    let one_radius = [radius(
        "r",
        vec![node("r", "a.rs"), node("c", "b.rs"), node("d", "a.rs")],
        vec![name_only("c", "r"), edge("d", "r", EdgeKind::Calls)],
    )];
    // Two definitions: `r1` with `x` reached name only; `r2` (overloads `p` and `q`) with `x` reached plainly, the
    // edge `x` -> `p` collected twice (line 3, then line 9).
    let two = vec![vec![node("r1", "a.rs")], vec![node("p", "c.rs"), node("q", "c.rs")]];
    let two_radii = [
        radius("r1", vec![node("r1", "a.rs"), node("x", "b.rs")], vec![name_only("x", "r1")]),
        radius("p", vec![node("p", "c.rs"), node("x", "b.rs")], vec![at_line(edge("x", "p", EdgeKind::Calls), 3)]),
        radius(
            "q",
            vec![node("q", "c.rs"), node("x", "b.rs")],
            vec![edge("x", "q", EdgeKind::Calls), at_line(edge("x", "p", EdgeKind::Calls), 9)],
        ),
    ];
    let plain_edge = |source: &str, target: &str, line: u32| {
        json!({"source": source, "target": target, "kind": "calls", "line": line, "provenance": null})
    };
    // (case, actual, expected)
    let cases: Vec<(&str, Value, Value)> = vec![
        (
            "one definition: marked edge carries confidence and nameOnly, plain edge does not",
            Value::Object(impact_json("r", 2, None, false, None, &one, &one_radius)),
            json!({
                "symbol": "r", "depth": 2, "targets": [head("r", "a.rs")], "ambiguous": false,
                "aggregation": "definition", "filteredOut": false,
                "definitions": [{
                    "definition": head("r", "a.rs"), "roots": ["r"], "nodeCount": 3, "edgeCount": 2,
                    "affected": [entry("r", "a.rs", false), entry("c", "b.rs", true), entry("d", "a.rs", false)],
                    "edges": [
                        {"source": "c", "target": "r", "kind": "calls",
                            "metadata": {"resolvedBy": "exact-match", "confidence": 0.9}, "provenance": null,
                            "confidence": 0.9, "nameOnly": true},
                        {"source": "d", "target": "r", "kind": "calls", "provenance": null},
                    ],
                }],
                "nodeCount": 3, "edgeCount": 2,
                "affected": [union_entry("r", "a.rs", false), union_entry("c", "b.rs", true),
                    union_entry("d", "a.rs", false)],
            }),
        ),
        (
            "two definitions: union, nodes and edges once, the last copy at the first place",
            Value::Object(impact_json("s", 3, Some("c.rs"), true, Some("a note"), &two, &two_radii)),
            json!({
                "symbol": "s", "depth": 3, "targets": [head("r1", "a.rs"), head("p", "c.rs"), head("q", "c.rs")],
                "ambiguous": true, "aggregation": "union", "file": "c.rs", "filteredOut": true, "note": "a note",
                "definitions": [
                    {
                        "definition": head("r1", "a.rs"), "roots": ["r1"], "nodeCount": 2, "edgeCount": 1,
                        "affected": [entry("r1", "a.rs", false), entry("x", "b.rs", true)],
                        "edges": [{"source": "x", "target": "r1", "kind": "calls",
                            "metadata": {"resolvedBy": "exact-match", "confidence": 0.9}, "provenance": null,
                            "confidence": 0.9, "nameOnly": true}],
                    },
                    {
                        "definition": head("p", "c.rs"), "roots": ["p", "q"], "nodeCount": 3, "edgeCount": 2,
                        "affected": [entry("p", "c.rs", false), entry("x", "b.rs", false), entry("q", "c.rs", false)],
                        "edges": [plain_edge("x", "p", 9),
                            {"source": "x", "target": "q", "kind": "calls", "provenance": null}],
                    },
                ],
                "nodeCount": 4, "edgeCount": 3,
                "affected": [union_entry("r1", "a.rs", false), union_entry("x", "b.rs", false),
                    union_entry("p", "c.rs", false), union_entry("q", "c.rs", false)],
            }),
        ),
        (
            "no definitions",
            Value::Object(impact_json("none", 2, None, false, Some("Symbol \"none\" not found"), &[], &[])),
            json!({
                "symbol": "none", "depth": 2, "targets": [], "ambiguous": false, "aggregation": "definition",
                "filteredOut": false, "note": "Symbol \"none\" not found", "definitions": [], "nodeCount": 0,
                "edgeCount": 0, "affected": [],
            }),
        ),
    ];
    for (case, actual, expected) in cases {
        assert_eq!(actual, expected, "{case}");
        assert_eq!(keys(&actual), keys(&expected), "{case}: key order");
        for (got, want) in actual["definitions"].as_array().unwrap().iter().zip(expected["definitions"].as_array().unwrap()) {
            assert_eq!(keys(got), keys(want), "{case}: definition key order");
        }
    }
}
