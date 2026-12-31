// codechi:test rit
//! The fork's collection (`codegraph.ts` at 4fdda779:2624-2640): per definition, the union over its overloads of
//! `getCallSites(id, direction)`, and the union across definitions. Nodes are keyed by id; call-site edges by
//! source, target, kind, line and column. Like a JavaScript `Map`, each keeps the first position and last value.

use super::collect_graph_definitions;
use ::shared::Edge;
use ::shared::Node;
use ::tool_support::project::test_project::TestProject;
use serde_json::json;

fn node(id: &str, path: &str) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": id.trim_end_matches(char::is_numeric), "qualifiedName": id,
        "filePath": path, "language": "typescript", "startLine": 1, "endLine": 1, "startColumn": 0, "endColumn": 0,
        "updatedAt": 0,
    }))
    .unwrap()
}

fn edge(source: &str, target: &str, kind: &str, line: u32) -> Edge {
    serde_json::from_value(json!({"source": source, "target": target, "kind": kind, "line": line})).unwrap()
}

/// `t1` and `t2` (one file), `u`, callers `a` and `b`, and a chain `c0 <- c1 <- c2 <- c3`.
fn project() -> TestProject {
    let nodes: Vec<Node> = [("t1", "t.ts"), ("t2", "t.ts"), ("u", "u.ts"), ("a", "a.ts"), ("b", "b.ts")]
        .iter()
        .map(|(id, path)| node(id, path))
        .chain((0..4).map(|i| node(&format!("c{i}"), "c.ts")))
        .collect();
    let edges = vec![
        edge("a", "t1", "calls", 1),
        edge("a", "t1", "calls", 2),
        edge("b", "t1", "calls", 3),
        edge("b", "t1", "references", 4),
        edge("a", "t2", "calls", 5),
        edge("a", "u", "calls", 6),
        edge("c1", "c0", "calls", 1),
        edge("c2", "c1", "calls", 2),
        edge("c3", "c2", "calls", 3),
    ];
    TestProject::with_rows("nav-collect", &nodes, &edges, &[], false)
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

fn keys(edges: &[Edge]) -> Vec<String> {
    edges.iter().map(|e| format!("{}->{}:{}", e.source, e.target, e.kind)).collect()
}

#[test]
fn rit_callers_are_collected_per_definition_over_its_overloads_and_in_a_union() {
    let p = project();
    let project = p.open();
    let groups = vec![vec![node("t1", "t.ts"), node("t2", "t.ts")], vec![node("u", "u.ts")]];
    let (collected, union) = collect_graph_definitions(&project, groups, "callers");
    assert_eq!(collected.len(), 2);
    assert_eq!(ids(&collected[0].group), ["t1", "t2"]);
    assert_eq!(ids(&collected[0].nodes), ["a", "b"]);
    assert_eq!(keys(&collected[0].edges), ["a->t1:calls", "a->t1:calls", "b->t1:calls", "b->t1:references", "a->t2:calls"]);
    assert_eq!(collected[0].edges.iter().map(|edge| edge.line).collect::<Vec<_>>(), [Some(1), Some(2), Some(3), Some(4), Some(5)]);
    assert_eq!(ids(&collected[1].nodes), ["a"]);
    assert_eq!(keys(&collected[1].edges), ["a->u:calls"]);
    assert_eq!(ids(&union.nodes), ["a", "b"]);
    assert_eq!(keys(&union.edges), ["a->t1:calls", "a->t1:calls", "b->t1:calls", "b->t1:references", "a->t2:calls", "a->u:calls"]);
    project.close().unwrap();
}

#[test]
fn rit_call_sites_on_same_line_with_distinct_columns_are_kept() {
    let nodes = vec![node("t", "t.ts"), node("a", "a.ts")];
    let mut first = edge("a", "t", "calls", 9);
    first.column = Some(1);
    let mut second = first.clone();
    second.column = Some(2);
    let p = TestProject::with_rows("nav-columns", &nodes, &[first, second], &[], false);
    let project = p.open();
    for (command, target) in [("callers", &nodes[0]), ("callees", &nodes[1])] {
        let (collected, union) = collect_graph_definitions(&project, vec![vec![target.clone()]], command);
        assert_eq!(collected[0].edges.iter().map(|e| e.column).collect::<Vec<_>>(), [Some(1), Some(2)]);
        assert_eq!(union.edges.len(), 2);
    }
    project.close().unwrap();
}

#[test]
fn rit_self_calls_are_rows_and_recursion_is_unioned_for_both_directions() {
    let nodes = vec![node("t", "t.ts"), node("u", "u.ts")];
    let edges = vec![edge("t", "t", "calls", 7), edge("u", "t", "calls", 9)];
    let p = TestProject::with_rows("nav-recursive", &nodes, &edges, &[], false);
    let project = p.open();
    for command in ["callers", "callees"] {
        let (collected, union) = collect_graph_definitions(&project, vec![vec![nodes[0].clone()], vec![nodes[1].clone()]], command);
        assert!(ids(&collected[0].nodes).contains(&"t"));
        assert!(collected[0].recursive.contains("t"));
        assert!(!collected[1].recursive.contains("t"));
        assert!(union.recursive.contains("t"));
    }
    project.close().unwrap();
}

#[test]
fn rit_callees_are_collected_at_depth_one() {
    let p = project();
    let project = p.open();
    let (collected, _) = collect_graph_definitions(&project, vec![vec![node("a", "a.ts")]], "callees");
    assert_eq!(ids(&collected[0].nodes), ["t1", "t2", "u"]);
    let (chain, _) = collect_graph_definitions(&project, vec![vec![node("c3", "c.ts")]], "callees");
    assert_eq!(ids(&chain[0].nodes), ["c2"]);
    project.close().unwrap();
}
