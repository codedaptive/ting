// codechi:test rit
//! The fork's command bodies (`codegraph.ts:2453-2464`, `2589-2600`): the defaults (`limit ||
//! '20'`, and for impact the tool's depth of 2 when `--depth` is absent, empty or not a number),
//! the not-found answer from the top five search names, and the file note. Callers and impact text
//! answers end with one blank line and the end lines of SPEC-ting-server rules 45 and 53;
//! callees answers end with one blank line, the `incomplete-index` completeness line only from an
//! unfinished or unrecorded index (rule 56), and the `Index:` lines.

use super::graph_command;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::Edge;
use ::shared::Node;
use ::store::{IndexCompletion, StateRead};
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};

fn node(id: &str, name: &str, path: &str) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
        "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

/// `parseToken` (lex.ts) called by `caller` (main.ts).
fn project() -> TestProject {
    let nodes = [node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")];
    let edges: Vec<Edge> = vec![serde_json::from_value(json!({"source": "c", "target": "p", "kind": "calls"})).unwrap()];
    TestProject::with_rows("nav-graph-command", &nodes, &edges, &[], true)
}

/// `command symbol` with `options` (long key, value): status and stdout.
fn run(command: &str, symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    let p = project();
    let project = p.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    let status = graph_command(command, &project, p.root(), &args, &G, &mut out).unwrap();
    project.close().unwrap();
    (status, String::from_utf8(out).unwrap())
}

fn json_answer(command: &str, symbol: &str, options: &[(&str, &str)]) -> Value {
    let mut options = options.to_vec();
    options.push(("--json", "true"));
    let (status, out) = run(command, symbol, &options);
    assert_eq!(status, 0, "{out}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"))
}

/// The end lines of an answer from the fixture's index, taken from its one layer's state, which records no revision:
/// for callers and impact the completeness line (`incomplete-index` alone when its last build or sync did not
/// finish, else `Complete.`) and the `Index:` line; for callees, which rule 45 does not name, the `incomplete-index`
/// line only when the job did not finish (rule 56), then the `Index:` line.
fn ends() -> (String, String) {
    let p = project();
    let opened = p.open();
    let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
    opened.close().unwrap();
    assert_eq!(states[0].recorded_revision, None);
    let index = format!("Index: no revision write {}\n", states[0].writes);
    match states[0].completion {
        IndexCompletion::Complete => (format!("\nComplete.\n{index}"), format!("\n{index}")),
        _ => {
            let line = "May be missing edges: the index's last build or sync did not finish";
            (format!("\n{line}\n{index}"), format!("\n{line}\n{index}"))
        }
    }
}

#[test]
fn rit_an_unknown_symbol_is_an_info_answer_that_succeeds() {
    let (end, callees_end) = ends();
    for (command, end) in [("callers", &end), ("callees", &callees_end), ("impact", &end)] {
        assert_eq!(run(command, "zzzq", &[]), (0, format!("{} Symbol \"zzzq\" not found in the index\n{end}", G.info)), "{command}");
    }
}

#[test]
fn rit_a_near_miss_suggests_the_searchs_names() {
    assert_eq!(
        run("callers", "parseTok", &[]),
        (0, format!("{} Symbol \"parseTok\" not found in the index — did you mean: parseToken?\n{}", G.info, ends().0))
    );
}

#[test]
fn rit_the_limit_defaults_to_twenty_when_absent_or_empty() {
    for options in [vec![], vec![("--limit", "")]] {
        let out = json_answer("callers", "parseToken", &options);
        assert_eq!((&out["limit"], &out["definitions"][0]["limit"]), (&json!(20), &json!(20)), "{options:?}");
        assert_eq!(out["total"], 1);
    }
    assert_eq!(json_answer("callees", "caller", &[("--limit", "abc")])["limit"], Value::Null);
    assert_eq!(json_answer("callees", "caller", &[("--limit", "7up")])["limit"], 7);
}

#[test]
fn rit_the_depth_defaults_to_two_when_absent_or_empty() {
    for options in [vec![], vec![("--depth", "")]] {
        assert_eq!(json_answer("impact", "parseToken", &options)["depth"], 2, "{options:?}");
    }
    assert_eq!(json_answer("impact", "parseToken", &[("--depth", "0")])["depth"], 1);
    assert_eq!(json_answer("impact", "parseToken", &[("--depth", "5")])["depth"], 5);
    assert_eq!(json_answer("impact", "parseToken", &[("--depth", "x")])["depth"], 2);
}

#[test]
fn rit_a_file_no_definition_matches_shows_all_with_the_note() {
    let note = "no definition of \"parseToken\" matches file \"nope.ts\" — showing all definitions instead.";
    let out = json_answer("callers", "parseToken", &[("--file", "nope.ts")]);
    assert_eq!((&out["file"], &out["filteredOut"], &out["note"]), (&json!("nope.ts"), &json!(true), &json!(note)));
    let (_, text) = run("callers", "parseToken", &[("--file", "nope.ts")]);
    assert!(text.starts_with(&format!("{} {note}\n\nCallers of \"parseToken\" (1):\n", G.warn)), "{text}");
    let matched = json_answer("callers", "parseToken", &[("--file", "lex.ts")]);
    assert_eq!((&matched["file"], &matched["filteredOut"]), (&json!("lex.ts"), &json!(false)));
    assert!(matched.get("note").is_none());
}
