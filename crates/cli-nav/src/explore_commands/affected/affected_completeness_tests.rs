// codechi:test rit
use super::affected_completeness::affected_completeness;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use ::tool_support::completeness::completeness_line;
use ::tool_support::project::test_project::{file_record, node, TestProject};
use serde_json::{json, Value};

fn nodes() -> Vec<Node> {
    let (ts, py) = (Language::Typescript, Language::Python);
    vec![
        node("core", NodeKind::Function, "src/core.ts", ts),
        node("user", NodeKind::Function, "src/user.ts", ts),
        node("spec", NodeKind::Function, "test/core.test.ts", ts),
        node("run", NodeKind::Method, "src/app.py", py),
        node("helper", NodeKind::Method, "src/lib.py", py),
    ]
}

/// A walked edge from `source` into `target`, as `inbound_file_edges` gives it, with `metadata`.
fn walked(source: &str, target: &str, line: u32, metadata: Value) -> (Edge, String, Node) {
    let all = nodes();
    let find = |id: &str| all.iter().find(|n| n.id == id).cloned().unwrap();
    let edge = Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: metadata.as_object().cloned(),
        line: Some(line),
        column: None,
        provenance: None,
    };
    (edge, find(source).file_path, find(target))
}

#[test]
fn zut_affected_completeness() {
    let files: Vec<_> = nodes().iter().map(|n| file_record(&n.file_path, n.language, 1)).collect();
    let project = TestProject::with_rows("affected-completeness", &nodes(), &[], &files, false);
    let project = project.open();
    let exact = walked("user", "core", 4, json!({"resolvedBy": "exact-match"}));
    let fuzzy = walked("spec", "core", 6, json!({"resolvedBy": "fuzzy", "confidence": 0.5}));
    let plain = walked("spec", "core", 8, Value::Null);
    // (row, changed, walked, cut depth, expected line)
    let rows: Vec<(&str, &[&str], Vec<(Edge, String, Node)>, Option<f64>, &str)> = vec![
        ("no reason applies", &["src/core.ts"], vec![], None, "Complete."),
        ("a name-only edge walked", &["src/core.ts"], vec![exact.clone(), plain.clone()], None,
            "May be missing edges: 1 edge bound by name only"),
        ("name-only edges counted once each, and the depth", &["src/core.ts"], vec![exact.clone(), exact, fuzzy], Some(3.0),
            "May be missing edges: 2 edges bound by name only; cut short by depth 3"),
        ("the changed files' nodes, then the walked targets", &["src/app.py"], vec![walked("user", "helper", 2, Value::Null)],
            None, "May be missing edges: dynamic dispatch can reach run, helper"),
    ];
    for (row, changed, walked, cut_at, expected) in rows {
        let changed: Vec<String> = changed.iter().map(|file| (*file).to_string()).collect();
        let completeness = affected_completeness(&project, &changed, &walked, cut_at);
        assert_eq!(completeness_line(&completeness), expected, "{row}");
    }
}
