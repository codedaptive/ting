// codechi:test rit
//! The callers and callees answer as read before printing: the definitions the symbol names, grouped and narrowed by
//! `--file`, their call sites, the fork's `limit || '20'`, and nothing for a symbol that names no definition.

use super::read_graph_answer;
use crate::nav_commands::support::NavArgs;
use ::shared::{Edge, Node};
use ::tool_support::project::test_project::TestProject;
use serde_json::json;

fn node(id: &str, name: &str, path: &str) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
        "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

fn args(symbol: &str, options: &[(&str, &str)]) -> NavArgs {
    NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    }
}

#[test]
fn zut_read_graph_answer() {
    let nodes = [node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")];
    let edges: Vec<Edge> = vec![serde_json::from_value(json!({"source": "c", "target": "p", "kind": "calls"})).unwrap()];
    let p = TestProject::with_rows("nav-read-graph-answer", &nodes, &edges, &[], true);
    let project = p.open();
    // (case, command, symbol, options, (targets, collected callers or callees, number, filtered out, has a note))
    let rows = [
        ("callers, default limit", "callers", "parseToken", vec![], Some((vec!["p"], vec!["c"], 20.0, false, false))),
        ("callees, a limit", "callees", "caller", vec![("--limit", "7up")], Some((vec!["c"], vec!["p"], 7.0, false, false))),
        ("an empty limit", "callers", "parseToken", vec![("--limit", "")], Some((vec!["p"], vec!["c"], 20.0, false, false))),
        ("a file no definition matches", "callers", "parseToken", vec![("--file", "nope.ts")], Some((vec!["p"], vec!["c"], 20.0, true, true))),
        ("not found", "callers", "zzzq", vec![], None),
    ];
    for (case, command, symbol, options, expected) in rows {
        let options = args(symbol, &options);
        let read = read_graph_answer(&project, p.root(), command, &options).unwrap();
        let got = read.map(|(answer, targets)| {
            assert_eq!((answer.command, answer.symbol, answer.collected.len()), (command, symbol, 1), "{case}");
            (
                targets.iter().map(|n| n.id.clone()).collect::<Vec<_>>(),
                answer.collected[0].nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>(),
                answer.number,
                answer.filtered_out,
                answer.note.is_some(),
            )
        });
        let expected = expected.map(|(targets, nodes, number, filtered, note)| {
            (targets.into_iter().map(String::from).collect(), nodes.into_iter().map(String::from).collect(), number, filtered, note)
        });
        assert_eq!(got, expected, "{case}");
    }
    project.close().unwrap();
}
