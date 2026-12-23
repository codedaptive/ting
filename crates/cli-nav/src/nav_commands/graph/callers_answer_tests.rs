// codechi:test rit
use super::callers_answer;
use crate::nav_commands::support::{set_index_job, NavArgs};
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, Node};
use ::store::{IndexCompletion, LayerState, StateRead};
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};
use std::path::Path;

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

fn layer_state(project: &TestProject) -> LayerState {
    let opened = project.open();
    let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
    opened.close().unwrap();
    states[0].clone()
}

fn run(project: &TestProject, symbol: &str, options: &[(&str, &str)]) -> (String, Vec<String>) {
    let opened = project.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    let mut files = Vec::new();
    assert_eq!(callers_answer(&opened, project.root(), &args, &G, &mut files, &mut out), Ok(::cli_support::Answered::from(0)));
    opened.close().unwrap();
    (String::from_utf8(out).unwrap(), files)
}

mod integration {
    use super::*;

    #[test]
    fn zit_unfinished_index_reports_waiting_references() {
        let fixture = project("nav-callers-waiting", &[("p", "parseToken", "lex.ts")], &[]);
        fixture.leave_unfinished(2);
        let detail = format!("the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution", fixture.root().display());
        let (text, _) = run(&fixture, "parseToken", &[("--json", "true")]);
        let answer: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            answer["completeness"]["reasons"][0]["detail"],
            detail
        );
        let (text, _) = run(&fixture, "parseToken", &[]);
        let expected = format!("May be missing edges: {detail}");
        assert!(text.lines().any(|line| line == expected), "{text}");
    }

    #[test]
    fn zit_callers_answer() {
        let p = project("nav-callers-answer", &[("p", "parseToken", "lex.ts"), ("c", "caller", "main.ts")], &[("c", "p")]);
        let unfinished = format!("the index's last build or sync did not finish in {}, and a sync is finishing it", p.root().display());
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
                vec!["lex.ts", "main.ts"],
                format!(
                    "\nCallers of \"parseToken\" (1):\n\nfunction parseToken (typescript) — lex.ts:1\n\
                     function    caller\n  main.ts:1\n\n{complete}\n{index}"
                ),
            ),
            (
                "cut by the limit",
                "parseToken",
                vec![("--limit", "0")],
                vec!["lex.ts"],
                format!(
                    "\nCallers of \"parseToken\" (0 of 1):\n\nfunction parseToken (typescript) — lex.ts:1\n\
                     Showing 0 of 1 callers; pass --limit 1 to show all.\n\n\
                     May be missing edges: cut short by the limit of 0{cut}\n{index}"
                ),
            ),
            ("not found", "zzzq", vec![], vec![], format!("{} Symbol \"zzzq\" not found in the index\n\n{complete}\n{index}", G.info)),
        ];
        for (case, symbol, options, paths, expected) in rows {
            let (text, files) = run(&p, symbol, &options);
            assert_eq!(files, paths, "{case}");
            assert_eq!(text, expected, "{case}");
        }
        let (text, files) = run(&p, "parseToken", &[("--json", "true")]);
        assert_eq!(files, ["lex.ts", "main.ts"]);
        let value: Value = serde_json::from_str(&text).unwrap();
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

        let two = project(
            "nav-callers-answer-two",
            &[("p", "parseToken", "lex.ts"), ("c", "caller", "main.ts"), ("q", "parseToken", "lex2.ts"), ("d", "other", "use.ts")],
            &[("c", "p"), ("d", "q")],
        );
        set_index_job(two.root(), false);
        let unfinished = format!("the index's last build or sync did not finish in {}, and a sync is finishing it", two.root().display());
        let index = format!("Index: no revision write {}\n", layer_state(&two).writes);
        let value: Value = serde_json::from_str(&run(&two, "parseToken", &[("--json", "true"), ("--limit", "1")]).0).unwrap();
        let cut = json!({"complete": false, "reasons": [
            {"kind": "cut-short", "detail": "cut short by the limit of 1"},
            {"kind": "incomplete-index", "detail": unfinished},
        ]});
        assert_eq!(value["completeness"], cut);
        let (text, _) = run(&two, "parseToken", &[("--limit", "1")]);
        assert!(text.ends_with(&format!("\n\nMay be missing edges: {unfinished}\n{index}")), "{text}");
    }
}
