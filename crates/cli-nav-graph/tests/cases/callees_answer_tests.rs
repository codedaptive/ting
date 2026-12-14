//! The callees command read in one state of the index: the fork's text, or the not-found line, then
//! one blank line, the `incomplete-index` completeness line only from an unfinished index, and the
//! `Index:` lines (SPEC-ting-server rules 53, 54 and 56); `--json` is the fork's object, or for
//! a symbol not found one object of `message`, with that `completeness` and `indexState` last.

use cli_nav_graph::graph_command;
use cli_nav_support::{set_index_job, NavArgs};
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, Node};
use graph_data::StateRead;
use ::store::{IndexCompletion, LayerState};
use ::tool_nav::handlers::callees::handle_callees;
use ::tool_support_project::test_project::TestProject;
use serde_json::{json, Map, Value};

/// `caller` (main.ts) calls `parseToken` (lex.ts), in an index whose last job finished or, when not
/// `finished`, was begun and never finished.
fn project(label: &str, finished: bool) -> TestProject {
    let node = |id: &str, name: &str, path: &str| -> Node {
        serde_json::from_value(json!({
            "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
            "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0,
            "endColumn": 0, "updatedAt": 0,
        }))
        .unwrap()
    };
    let edge: Edge =
        serde_json::from_value(json!({"source": "c", "target": "p", "kind": "calls"})).unwrap();
    let nodes = [node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")];
    let p = TestProject::with_rows(label, &nodes, &[edge], &[], true);
    set_index_job(p.root(), finished);
    p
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
    assert_eq!(graph_command("callees", &opened, project.root(), &args, &G, &mut out), Ok(0));
    opened.close().unwrap();
    String::from_utf8(out).unwrap()
}

/// The keys of a JSON object answer, in order.
fn keys(text: &str) -> (Value, Vec<String>) {
    let value: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let keys = value.as_object().unwrap().keys().cloned().collect();
    (value, keys)
}

mod integration {
    use super::*;

    #[test]
    fn zit_callees_answer() {
        let unfinished = "the index's last build or sync did not finish";
        let indexes = [
            ("finished", project("nav-callees-answer-finished", true), IndexCompletion::Complete, String::new(), None),
            (
                "unfinished",
                project("nav-callees-answer-unfinished", false),
                IndexCompletion::Incomplete,
                format!("May be missing edges: {unfinished}\n"),
                Some(json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": unfinished}]})),
            ),
        ];
        for (index_case, p, completion, line, completeness) in indexes {
            // The fixture's index records no revision; its write count comes from it.
            let state = layer_state(&p);
            assert_eq!((state.recorded_revision.as_deref(), state.completion), (None, completion), "{index_case}");
            let end = format!("{line}Index: no revision write {}\n", state.writes);
            let rows = [
                (
                    "found",
                    "caller",
                    format!(
                        "\nCallees of \"caller\" (1):\n\nfunction caller (typescript) — main.ts:1\n\
                         function    parseToken\n  lex.ts:1\n\n{end}"
                    ),
                ),
                ("not found", "zzzq", format!("{} Symbol \"zzzq\" not found in the index\n\n{end}", G.info)),
                (
                    "not found, near",
                    "parseTok",
                    format!("{} Symbol \"parseTok\" not found in the index — did you mean: parseToken?\n\n{end}", G.info),
                ),
            ];
            for (case, symbol, expected) in rows {
                assert_eq!(run(&p, symbol, &[]), expected, "{index_case}: {case}");
            }
            let json = [("--json", "true")];
            let tail: &[&str] = if completeness.is_some() { &["completeness", "indexState"] } else { &["indexState"] };
            let (found, found_keys) = keys(&run(&p, "caller", &json));
            assert_eq!(&found_keys[found_keys.len() - tail.len()..], tail, "{index_case}: {found}");
            assert_eq!(found["callees"][0]["name"], "parseToken", "{found}");
            let (missing, missing_keys) = keys(&run(&p, "zzzq", &json));
            assert_eq!(missing_keys, [&["message"][..], tail].concat(), "{index_case}: {missing}");
            assert_eq!(missing["message"], json!(format!("{} Symbol \"zzzq\" not found in the index", G.info)));
            for (case, answer) in [("found", &found), ("not found", &missing)] {
                assert_eq!(answer.get("completeness"), completeness.as_ref(), "{index_case}: {case}");
                let layer = &answer["indexState"][0];
                assert_eq!((&layer["revision"], &layer["writes"]), (&Value::Null, &json!(state.writes)), "{case}");
            }
        }
    }

    /// From a finished index, where neither gives a completeness line, the CLI ends as the tool does.
    #[test]
    fn zit_callees_answer_ends_as_the_tool_does() {
        let p = project("nav-callees-answer-tool", true);
        let opened = p.open();
        for symbol in ["caller", "zzzq"] {
            let args = Map::from_iter([("symbol".to_string(), json!(symbol))]);
            let tool = handle_callees(&opened, &args, None).content[0].text.clone();
            let cli = run(&p, symbol, &[]);
            // The tool's text has no newline after its last line; the CLI's ends with one.
            let tool_end = format!("{tool}\n").rsplit_once("\n\n").map(|(_, end)| end.to_string());
            let cli_end = cli.rsplit_once("\n\n").map(|(_, end)| end.to_string());
            assert_eq!(cli_end, tool_end, "{symbol}: {cli:?} against {tool:?}");
        }
        opened.close().unwrap();
    }
}
