// codechi:test rit
use std::collections::HashSet;

use super::caller_rows::CallerRows;
use super::callers_json::callers_json;
use ::shared::{Edge, EdgeKind, Node, NodeKind, Provenance};
use ::tool_support::handlers::test_graph::{edge, symbol};
use serde_json::{json, Value};

fn node(id: &str, path: &str, line: u32) -> Node {
    symbol(id, NodeKind::Function, id, path, line)
}

fn site(source: &str, target: &str, kind: EdgeKind, line: u32) -> Edge {
    Edge { line: Some(line), ..edge(source, target, kind) }
}

fn rows(group: Vec<Node>, nodes: Vec<Node>, edges: Vec<Edge>, recursive: &[&str]) -> CallerRows {
    CallerRows { group, nodes, edges, recursive: recursive.iter().map(|id| id.to_string()).collect::<HashSet<_>>() }
}

struct Case {
    label: &'static str,
    file: Option<&'static str>,
    filtered_out: bool,
    note: Option<&'static str>,
    collected: Vec<CallerRows>,
    union: CallerRows,
    limit: f64,
    expected: Value,
}

fn one_definition() -> Case {
    // `t` in a.rs is called by `x` (b.rs) at lines 5 and 2 and referenced at 5, and calls itself at line 3.
    let edges = vec![
        site("x", "t", EdgeKind::Calls, 5),
        site("x", "t", EdgeKind::Calls, 2),
        site("x", "t", EdgeKind::References, 5),
        Edge { provenance: Some(Provenance::TreeSitter), ..site("t", "t", EdgeKind::Calls, 3) },
    ];
    let callers = vec![node("x", "b.rs", 4), node("t", "a.rs", 1)];
    Case {
        label: "one definition, whole limit",
        file: None,
        filtered_out: false,
        note: None,
        collected: vec![rows(vec![node("t", "a.rs", 1)], callers.clone(), edges.clone(), &["t"])],
        union: rows(vec![], callers, edges, &["t"]),
        limit: 20.0,
        expected: json!({
            "symbol": "t",
            "targets": [{"name": "t", "kind": "function", "filePath": "a.rs", "startLine": 1, "id": "t",
                "qualifiedName": "t", "language": "rust"}],
            "ambiguous": false,
            "aggregation": "definition",
            "filteredOut": false,
            "definitions": [{
                "definition": {"name": "t", "kind": "function", "filePath": "a.rs", "startLine": 1, "id": "t",
                    "qualifiedName": "t", "language": "rust"},
                "roots": ["t"],
                "callers": [
                    {"id": "x", "name": "x", "kind": "function", "filePath": "b.rs", "startLine": 4,
                        "relationships": ["calls", "references"], "lines": [2, 5], "recursive": false},
                    {"id": "t", "name": "t", "kind": "function", "filePath": "a.rs", "startLine": 1,
                        "relationships": ["calls"], "lines": [3], "recursive": true},
                ],
                "edges": [
                    {"source": "x", "target": "t", "kind": "calls", "line": 5, "provenance": null},
                    {"source": "x", "target": "t", "kind": "calls", "line": 2, "provenance": null},
                    {"source": "x", "target": "t", "kind": "references", "line": 5, "provenance": null},
                    {"source": "t", "target": "t", "kind": "calls", "line": 3, "provenance": "tree-sitter"},
                ],
                "total": 2,
                "limit": 20,
                "truncated": false,
            }],
            "callers": [
                {"name": "x", "kind": "function", "filePath": "b.rs", "startLine": 4,
                    "relationships": ["calls", "references"], "lines": [2, 5], "recursive": false},
                {"name": "t", "kind": "function", "filePath": "a.rs", "startLine": 1,
                    "relationships": ["calls"], "lines": [3], "recursive": true},
            ],
            "total": 2,
            "limit": 20,
            "truncated": false,
        }),
    }
}

fn two_definitions_cut() -> Case {
    // Definition one: overloads `p` and `q` in a.rs, called by `x`. Definition two: `r` in c.rs, called by `y` then
    // `x`. A limit of 1.5 lists one caller each, so the second definition and the union are cut.
    Case {
        label: "two definitions, fractional limit cuts",
        file: Some("e.rs"),
        filtered_out: true,
        note: Some("N"),
        collected: vec![
            rows(vec![node("p", "a.rs", 1), node("q", "a.rs", 8)], vec![node("x", "b.rs", 4)],
                vec![site("x", "p", EdgeKind::Calls, 6)], &[]),
            rows(vec![node("r", "c.rs", 2)], vec![node("y", "d.rs", 3), node("x", "b.rs", 4)],
                vec![site("y", "r", EdgeKind::Calls, 7), site("x", "r", EdgeKind::Calls, 9)], &[]),
        ],
        union: rows(vec![], vec![node("x", "b.rs", 4), node("y", "d.rs", 3)],
            vec![site("x", "p", EdgeKind::Calls, 6), site("y", "r", EdgeKind::Calls, 7), site("x", "r", EdgeKind::Calls, 9)],
            &[]),
        limit: 1.5,
        expected: json!({
            "symbol": "t",
            "targets": [
                {"name": "p", "kind": "function", "filePath": "a.rs", "startLine": 1, "id": "p", "qualifiedName": "p",
                    "language": "rust"},
                {"name": "q", "kind": "function", "filePath": "a.rs", "startLine": 8, "id": "q", "qualifiedName": "q",
                    "language": "rust"},
                {"name": "r", "kind": "function", "filePath": "c.rs", "startLine": 2, "id": "r", "qualifiedName": "r",
                    "language": "rust"},
            ],
            "ambiguous": true,
            "aggregation": "union",
            "file": "e.rs",
            "filteredOut": true,
            "note": "N",
            "definitions": [
                {
                    "definition": {"name": "p", "kind": "function", "filePath": "a.rs", "startLine": 1, "id": "p",
                        "qualifiedName": "p", "language": "rust"},
                    "roots": ["p", "q"],
                    "callers": [{"id": "x", "name": "x", "kind": "function", "filePath": "b.rs", "startLine": 4,
                        "relationships": ["calls"], "lines": [6], "recursive": false}],
                    "edges": [{"source": "x", "target": "p", "kind": "calls", "line": 6, "provenance": null}],
                    "total": 1,
                    "limit": 1.5,
                    "truncated": false,
                },
                {
                    "definition": {"name": "r", "kind": "function", "filePath": "c.rs", "startLine": 2, "id": "r",
                        "qualifiedName": "r", "language": "rust"},
                    "roots": ["r"],
                    "callers": [{"id": "y", "name": "y", "kind": "function", "filePath": "d.rs", "startLine": 3,
                        "relationships": ["calls"], "lines": [7], "recursive": false}],
                    "edges": [{"source": "y", "target": "r", "kind": "calls", "line": 7, "provenance": null}],
                    "total": 2,
                    "limit": 1.5,
                    "truncated": true,
                },
            ],
            "callers": [{"name": "x", "kind": "function", "filePath": "b.rs", "startLine": 4,
                "relationships": ["calls"], "lines": [6, 9], "recursive": false}],
            "total": 2,
            "limit": 1.5,
            "truncated": true,
        }),
    }
}

fn not_found() -> Case {
    Case {
        label: "not found",
        file: None,
        filtered_out: false,
        note: Some("No symbol \"t\" found in the index"),
        collected: vec![],
        union: CallerRows::default(),
        limit: 20.0,
        expected: json!({
            "symbol": "t",
            "targets": [],
            "ambiguous": false,
            "aggregation": "definition",
            "filteredOut": false,
            "note": "No symbol \"t\" found in the index",
            "definitions": [],
            "callers": [],
            "total": 0,
            "limit": 20,
            "truncated": false,
        }),
    }
}

#[test]
fn callers_json_object() {
    // Compared as serialized text, so key order and integer-versus-float limits count.
    let mut failures = Vec::new();
    for case in [one_definition(), two_definitions_cut(), not_found()] {
        let got = callers_json("t", case.file, case.filtered_out, case.note, &case.collected, &case.union, case.limit);
        let got = serde_json::to_string(&Value::Object(got)).unwrap();
        let expected = serde_json::to_string(&case.expected).unwrap();
        if got != expected {
            failures.push(format!("{}:\n got      {got}\n expected {expected}", case.label));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
