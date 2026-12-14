//! `answer_implementations` on a real store (fork 4fdda779 src/bin/codegraph.ts:2923-2998), read
//! in one state of the index and naming it (SPEC-ting-server rules 53 and 54). From a finished
//! index, with no completeness: the not-found
//! answer with the top search names (2925-2928) and the not-a-type sentence (2929-2933), each
//! followed by a blank line and the `Index:` line of the state read, or under `--json` one object
//! of `message` and `indexState`; the `--file` miss note (2936-2939); the JSON (2968-2983) and
//! text (2984-2998) answers for an interface with one implementor, ending with `indexState` or the
//! `Index:` line; and a shown file that differs on disk, named by `Stale:` or `staleFiles`. From an
//! unfinished index, the found and not-found answers carry `incomplete-index` alone (rule 56).

use cli_nav_hierarchy::answer_implementations;
use cli_nav_support::{set_index_job, NavArgs};
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, FileRecord, Language, Node};
use graph_data::StateRead;
use ::tool_support_project::test_project::{file_record, TestProject};
use serde_json::{json, Value};
use std::path::Path;

fn node(id: &str, kind: &str, name: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": kind, "name": name, "qualifiedName": name, "filePath": path,
        "language": "typescript", "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

/// `interface Shape` (shapes.ts:1), `class Square implements Shape` (shapes.ts:2), `function measure`
/// (shapes.ts:4), and a second `interface Shape` (other.ts:1) with no implementor, in a finished index.
fn project() -> TestProject {
    project_with("nav-implementations-answer", &[], true)
}

/// The project's rows and `files`, in an index whose last job finished or, when not `finished`, was begun and never
/// finished.
fn project_with(label: &str, files: &[FileRecord], finished: bool) -> TestProject {
    let nodes = [
        node("shape", "interface", "Shape", "shapes.ts", 1),
        node("square", "class", "Square", "shapes.ts", 2),
        node("measure", "function", "measure", "shapes.ts", 4),
        node("other-shape", "interface", "Shape", "other.ts", 1),
    ];
    let edges: Vec<Edge> =
        vec![serde_json::from_value(json!({"source": "square", "target": "shape", "kind": "implements"})).unwrap()];
    let p = TestProject::with_rows(label, &nodes, &edges, files, true);
    set_index_job(p.root(), finished);
    p
}

fn run(symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    run_on(&project(), symbol, options)
}

fn run_on(p: &TestProject, symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    let project = p.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    let status = answer_implementations(&project, p.root(), &args, &G, &mut out).unwrap();
    project.close().unwrap();
    (status, String::from_utf8(out).unwrap())
}

/// `text`, a JSON answer read from one layer, with that layer's folder, which must be the project
/// `root`, written `<root>`.
fn masked(text: &str, root: &Path) -> String {
    let value: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let folder = value["indexState"][0]["folder"].as_str().unwrap_or_else(|| panic!("{text}"));
    assert!(Path::new(folder).ends_with(root.file_name().unwrap()), "{folder}");
    text.replace(folder, "<root>")
}

/// The write count of `p`'s one layer, read from its index, which records no revision.
fn writes(p: &TestProject) -> u64 {
    let opened = p.open();
    let StateRead::Read { states, .. } = (&opened as &dyn tool_protocol::ProjectHandle).read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
    opened.close().unwrap();
    assert_eq!(states[0].recorded_revision, None);
    states[0].writes
}

/// The blank line and the `Index:` line of a text answer from `p`'s index.
fn index(p: &TestProject) -> String {
    format!("\n\nIndex: no revision write {}\n", writes(p))
}

/// The guidance object `--json` answers in place of entries from `p`'s index, `message` written as in JSON.
fn guidance(p: &TestProject, message: &str) -> String {
    format!(
        "{{\n  \"message\": \"{}\",\n  \"indexState\": [\n    {{\n      \
         \"folder\": \"<root>\",\n      \"revision\": null,\n      \"writes\": {}\n    \
         }}\n  ]\n}}\n",
        message.replace('"', "\\\""),
        writes(p)
    )
}

#[path = "implementation_guidance.rs"]
mod implementation_guidance;
#[path = "implementation_output.rs"]
mod implementation_output;
