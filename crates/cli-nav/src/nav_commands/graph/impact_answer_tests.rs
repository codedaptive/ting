// codechi:test rit
//! The impact command through the impact tool's JSON answer: the fork's text with entries reached only through
//! uncertain edges marked (SPEC-ting-server rule 49), or the not-found line, then one blank line and the end
//! lines of rules 45 and 53; `--json` is the tool's object as it is.

use super::impact_answer;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, Node};
use ::store::{IndexCompletion, LayerState, StateRead};
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};

/// `parseToken` (lex.ts) called by `caller` (main.ts) through an edge bound by fuzzy name match: name only.
fn project() -> TestProject {
    let node = |id: &str, name: &str, path: &str| -> Node {
        serde_json::from_value(json!({
            "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
            "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
        }))
        .unwrap()
    };
    let edge: Edge = serde_json::from_value(json!({
        "source": "c", "target": "p", "kind": "calls", "metadata": {"resolvedBy": "fuzzy", "confidence": 0.5},
    }))
    .unwrap();
    let nodes = [node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")];
    TestProject::with_rows("nav-impact-answer", &nodes, &[edge], &[], true)
}

/// The project's one layer state, read from its index.
fn layer_state(project: &TestProject) -> LayerState {
    let opened = project.open();
    let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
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
    assert_eq!(impact_answer(&opened, &args, &G, &mut out), Ok(0));
    opened.close().unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn zut_impact_answer() {
    let p = project();
    let state = layer_state(&p);
    assert_eq!(state.recorded_revision, None);
    let unfinished: Option<&str> =
        (state.completion != IndexCompletion::Complete).then_some("the index's last build or sync did not finish, and a sync is finishing it");
    let index = format!("Index: no revision write {}\n", state.writes);
    let found_end = match unfinished {
        Some(detail) => format!("May be missing edges: 1 edge bound by name only; {detail}"),
        None => "May be missing edges: 1 edge bound by name only".to_string(),
    };
    let missing_end = match unfinished {
        Some(detail) => format!("May be missing edges: {detail}"),
        None => "Complete.".to_string(),
    };
    let rows = [
        (
            "found: the fork's text, the uncertain entry marked, then the end",
            "parseToken",
            format!(
                "\nImpact of changing \"parseToken\" — 2 affected symbols:\n\nfunction parseToken (typescript) — lex.ts:1\n\
                 lex.ts\n  function    parseToken:1\n\n\
                 main.ts\n  function    caller:1 [reached only through uncertain edges]\n\n\
                 {found_end}\n{index}"
            ),
        ),
        (
            "not found: the info line, then the end",
            "zzzq",
            format!("{} Symbol \"zzzq\" not found in the index\n\n{missing_end}\n{index}", G.info),
        ),
    ];
    for (case, symbol, expected) in rows {
        assert_eq!(run(&p, symbol, &[]), expected, "{case}");
    }
    let printed = run(&p, "parseToken", &[("--json", "true"), ("--file", "lex.ts")]);
    assert!(printed.starts_with("{\n  \"symbol\": \"parseToken\",\n  \"depth\": 2,\n"), "{printed}");
    let value: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!((&value["file"], &value["filteredOut"]), (&json!("lex.ts"), &json!(false)));
    let affected = &value["definitions"][0]["affected"];
    assert_eq!((&affected[0]["uncertainPath"], &affected[1]["id"], &affected[1]["uncertainPath"]), (&json!(false), &json!("c"), &json!(true)));
    let kinds: Vec<&str> = value["completeness"]["reasons"].as_array().unwrap().iter().map(|r| r["kind"].as_str().unwrap()).collect();
    let expected_kinds: &[&str] = if unfinished.is_some() { &["name-only", "incomplete-index"] } else { &["name-only"] };
    assert_eq!(kinds, expected_kinds);
    assert_eq!((&value["indexState"][0]["revision"], &value["indexState"][0]["writes"]), (&Value::Null, &json!(state.writes)));
}

mod integration {
    use super::*;
    use ::tool_nav::handlers::impact::handle_impact;
    use ::tool_support::completeness::state_end_lines;
    use serde_json::Map;

    fn project() -> TestProject {
        let node = |id: &str, name: &str, path: &str| -> Node {
            serde_json::from_value(json!({
                "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
                "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
            }))
            .unwrap()
        };
        let edge: Edge = serde_json::from_value(json!({"source": "c", "target": "p", "kind": "calls"})).unwrap();
        TestProject::with_rows("nav-impact-state", &[node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")], &[edge], &[], true)
    }

    #[test]
    fn zit_state_end_lines_end_the_tools_text_answer() {
        let p = project();
        let project = p.open();
        for symbol in ["parseToken", "zzzq"] {
            let args = |format: Option<&str>| -> Map<String, Value> {
                let mut args = Map::new();
                args.insert("symbol".into(), json!(symbol));
                if let Some(format) = format {
                    args.insert("format".into(), json!(format));
                }
                args
            };
            let value: Value = serde_json::from_str(&handle_impact(&project, &args(Some("json")), None).content[0].text).unwrap();
            let text = handle_impact(&project, &args(None), None).content[0].text.clone();
            let lines = state_end_lines(&value);
            assert!(format!("{text}\n").ends_with(&format!("\n\n{lines}")), "{symbol}: {text:?} does not end with {lines:?}");
        }
        project.close().unwrap();
    }
}
