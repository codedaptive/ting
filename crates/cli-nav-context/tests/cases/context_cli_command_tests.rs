//! The context command's answer in the server, over a real index opened through a server table.

use cli_nav_context::ContextCliCommand;
use ::cli_support::{GlyphChoice, ASCII_GLYPHS};
use ::index::{index_repo, IndexOptions};
use ::search::search::corpus::SearchWriter;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use ::shared::test_support::TempDir;
use ::store::{location::database_path, Store};
use ::tool_explore::explore::context::{
    build_call_paths_section, build_low_confidence_note, build_task_context,
    find_relevant_context, format_context_as_markdown, BuildContextOptions,
    FindRelevantContextOptions,
};
use ::tool_support::project::{open_indexed_project, IndexedProject};
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

const TASK: &[&str] = &["parseToken", "expiry", "handling"];

/// The server's answer to `context <args>` for the index at `root`: exit code, stdout, stderr.
fn run(args: &[&str], root: &Path) -> (i32, String, String) {
    let request = CliCommandRequest {
        command: "context".into(),
        args: args.iter().map(|arg| arg.to_string()).collect(),
        launch_dir: root.to_path_buf(),
        start: root.to_path_buf(),
        start_is_root: false,
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
        env: Default::default(),
        stdin: None,
    };
    let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
    let answer = ContextCliCommand.answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
    (answer.exit_code, answer.stdout, answer.stderr)
}

fn indexed(label: &str) -> TempDir {
    indexed_source(label, concat!(
        "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
        "export function parseTokenExpiry(t: string){ return Date.parse(t); }\n",
    ))
}

fn indexed_source(label: &str, source: &str) -> TempDir {
    let dir = TempDir::new(label);
    std::fs::create_dir(dir.path.join("src")).unwrap();
    std::fs::write(dir.path.join("src/auth.ts"), source).unwrap();
    let db = database_path(&dir.path);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    dir
}

fn json(args: &[&str], root: &Path) -> Value {
    let (status, out, err) = run(args, root);
    assert_eq!((status, err.as_str()), (0, ""));
    assert!(out.ends_with('\n'));
    serde_json::from_str(&out).unwrap()
}

/// The member names of `value`, in order.
fn keys(value: &Value) -> Vec<&str> {
    value.as_object().unwrap().keys().map(String::as_str).collect()
}

#[test]
fn rit_json_format_has_query_nodes_and_code_blocks() {
    let dir = indexed("context-json");
    let value = json(&["--format", "json", TASK[0], TASK[1], TASK[2]], &dir.path);
    assert_eq!(value["query"], "parseToken expiry handling");
    assert!(!value["nodes"].as_array().unwrap().is_empty());
    assert!(!value["codeBlocks"].as_array().unwrap().is_empty());
    // SPEC-ting-server rule 53: the state read is the last member; a fixture outside version control
    // records no revision, and its one cold build is write 1.
    assert_eq!(
        keys(&value),
        ["query", "summary", "entryPoints", "nodes", "edges", "codeBlocks", "relatedFiles", "stats", "indexState"]
    );
    let state = &value["indexState"];
    assert_eq!((state[0]["revision"].clone(), state[0]["writes"].clone()), (Value::Null, serde_json::json!(1)));
    assert_eq!(state.as_array().unwrap().len(), 1);
}

#[test]
fn rit_a_named_file_that_differs_on_disk_is_stale() {
    let dir = indexed("context-stale");
    std::fs::write(dir.path.join("src/auth.ts"), "export function changed() {}\n").unwrap();
    let value = json(&["--format", "json", TASK[0], TASK[1], TASK[2]], &dir.path);
    assert_eq!(keys(&value).last().copied(), Some("staleFiles"));
    assert_eq!(value["staleFiles"], serde_json::json!(["src/auth.ts"]));
    let (status, out, err) = run(TASK, &dir.path);
    assert_eq!((status, err.as_str()), (0, ""));
    assert!(out.ends_with("\n\nStale: src/auth.ts\nIndex: no revision write 1\n"), "{out}");
}

#[test]
fn rit_max_nodes_one_bounds_the_symbol_set() {
    let dir = indexed("context-max-one");
    let value = json(&["--format", "json", "--max-nodes", "1", TASK[0], TASK[1], TASK[2]], &dir.path);
    assert_eq!(value["nodes"].as_array().unwrap().len(), 1);
}

#[test]
fn rit_no_code_omits_blocks_but_preserves_nodes() {
    let dir = indexed("context-no-code");
    let value = json(&["--format", "json", "--max-nodes", "8", "--no-code", TASK[0], TASK[1], TASK[2]], &dir.path);
    assert_eq!(value["codeBlocks"], serde_json::json!([]));
    assert!(!value["nodes"].as_array().unwrap().is_empty());
}
#[path = "context_markdown.rs"]
mod context_markdown;
