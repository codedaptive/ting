//! The callers command read in one state of the index: the fork's text (but for its empty lines, rule 47), or the not-found line, then
//! one blank line, the completeness line and the `Index:` lines (SPEC-ting-server rules 45, 53
//! and 54); `--json` is the fork's object with `completeness` and `indexState` last. The not-found
//! object under `--json` is `zit_cli_callers_missing_symbol_is_json`'s (crates/tessera/tests/cli).

use cli_nav_graph::graph_command;
use cli_nav_support::{set_index_job, NavArgs};
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, Node};
use graph_data::StateRead;
use ::store::{IndexCompletion, LayerState};
use ::tool_support_project::test_project::TestProject;
use serde_json::{json, Value};
use std::path::Path;

/// A project named `name` of the functions `(id, name, file)` and the `calls` edges `(source, target)` between them.
fn project(name: &str, functions: &[(&str, &str, &str)], calls: &[(&str, &str)]) -> TestProject {
    let nodes: Vec<Node> = functions
        .iter()
        .map(|(id, name, path)| {
            serde_json::from_value(json!({
                "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
                "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
            }))
            .unwrap()
        })
        .collect();
    let edges: Vec<Edge> = calls
        .iter()
        .map(|(source, target)| serde_json::from_value(json!({"source": source, "target": target, "kind": "calls"})).unwrap())
        .collect();
    TestProject::with_rows(name, &nodes, &edges, &[], true)
}

/// The project's one layer state, read from its index.
fn layer_state(project: &TestProject) -> LayerState {
    let opened = project.open();
    let StateRead::Read { states, .. } = (&opened as &dyn tool_protocol::ProjectHandle).read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
    opened.close().unwrap();
    states[0].clone()
}

fn run(project: &TestProject, symbol: &str, options: &[(&str, &str)]) -> String {
    let opened = project.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    assert_eq!(graph_command("callers", &opened, project.root(), &args, &G, &mut out), Ok(0));
    opened.close().unwrap();
    String::from_utf8(out).unwrap()
}

mod integration {
    use super::*;

    #[test]
    fn zit_callers_answer() {
        // `parseToken` (lex.ts) called by `caller` (main.ts).
        let p = project("nav-callers-answer", &[("p", "parseToken", "lex.ts"), ("c", "caller", "main.ts")], &[("c", "p")]);
        let unfinished = "the index's last build or sync did not finish";
        // The fixture's index records no revision; whether its last job finished and its write count come from it.
        let state = layer_state(&p);
        assert_eq!(state.recorded_revision, None);
        let finished = state.completion == IndexCompletion::Complete;
        let index = format!("Index: no revision write {}\n", state.writes);
        let complete = if finished { "Complete.".to_string() } else { format!("May be missing edges: {unfinished}") };
        let cut = if finished { String::new() } else { format!("; {unfinished}") };
        let rows = [
            (
                "found",
                "parseToken",
                vec![],
                format!(
                    "\nCallers of \"parseToken\" (1):\n\nfunction parseToken (typescript) — lex.ts:1\n\
                     function    caller\n  main.ts:1\n\n{complete}\n{index}"
                ),
            ),
            (
                "cut by the limit",
                "parseToken",
                vec![("--limit", "0")],
                format!(
                    "\nCallers of \"parseToken\" (0 of 1):\n\nfunction parseToken (typescript) — lex.ts:1\n\
                     Showing 0 of 1; pass --limit 1 to widen.\n\n\
                     May be missing edges: cut short by the limit of 0{cut}\n{index}"
                ),
            ),
            ("not found", "zzzq", vec![], format!("{} Symbol \"zzzq\" not found in the index\n\n{complete}\n{index}", G.info)),
        ];
        for (case, symbol, options, expected) in rows {
            assert_eq!(run(&p, symbol, &options), expected, "{case}");
        }
        let value: Value = serde_json::from_str(&run(&p, "parseToken", &[("--json", "true")])).unwrap();
        let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            ["symbol", "targets", "ambiguous", "aggregation", "filteredOut", "definitions", "callers", "total", "limit", "truncated", "completeness", "indexState"]
        );
        let completeness = if finished {
            json!({"complete": true, "reasons": []})
        } else {
            json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": unfinished}]})
        };
        assert_eq!(value["completeness"], completeness);
        let layer = &value["indexState"][0];
        assert_eq!((&layer["revision"], &layer["writes"]), (&Value::Null, &json!(state.writes)));
        assert!(Path::new(layer["folder"].as_str().unwrap()).ends_with(p.root().file_name().unwrap()), "{layer}");

        // Two `parseToken` definitions with one caller each, in an index whose job was begun and never finished:
        // under `--limit 1` the JSON union of 2 callers is cut short, while each definition's text list of 1 is not.
        let two = project(
            "nav-callers-answer-two",
            &[("p", "parseToken", "lex.ts"), ("c", "caller", "main.ts"), ("q", "parseToken", "lex2.ts"), ("d", "other", "use.ts")],
            &[("c", "p"), ("d", "q")],
        );
        set_index_job(two.root(), false);
        let index = format!("Index: no revision write {}\n", layer_state(&two).writes);
        let value: Value = serde_json::from_str(&run(&two, "parseToken", &[("--json", "true"), ("--limit", "1")])).unwrap();
        let cut = json!({"complete": false, "reasons": [
            {"kind": "cut-short", "detail": "cut short by the limit of 1"},
            {"kind": "incomplete-index", "detail": unfinished},
        ]});
        assert_eq!(value["completeness"], cut);
        let text = run(&two, "parseToken", &[("--limit", "1")]);
        assert!(text.ends_with(&format!("\n\nMay be missing edges: {unfinished}\n{index}")), "{text}");
    }
}
