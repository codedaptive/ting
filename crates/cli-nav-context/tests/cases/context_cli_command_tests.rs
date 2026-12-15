//! The context command reads the supplied project and its in-memory sources.

use cli_nav_context::ContextCliCommand;
use cli_support_terminal::{GlyphChoice, ASCII_GLYPHS};
use project_fake::{FakeProject, Table};
use tool_protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use serde_json::Value;
use std::sync::Arc;

const TASK: &[&str] = &["parseToken", "expiry", "handling"];

/// The server's answer to `context <args>` for the index at `root`: exit code, stdout, stderr.
fn run(args: &[&str], project: &Arc<FakeProject>) -> (i32, String, String) {
    let root = &project.root;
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
    let mut table = Table::default();
    table.register(None, project.clone());
    let projects = Arc::new(table);
    let answer = ContextCliCommand(|_, _| false).answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
    (answer.exit_code, answer.stdout, answer.stderr)
}

fn indexed(label: &str) -> Arc<FakeProject> {
    indexed_source(label, concat!(
        "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
        "export function parseTokenExpiry(t: string){ return Date.parse(t); }\n",
    ))
}

fn indexed_source(label: &str, source: &str) -> Arc<FakeProject> {
    let path = "src/auth.ts";
    let names = ["parseToken", "parseTokenExpiry", "parseExpiryValue"];
    let names = &names[..source.lines().count()];
    let nodes: Vec<_> = names.iter().enumerate().map(|(i, name)| {
        project_fake::node(name, name, "function", "typescript", path, i as u32 + 1)
    }).collect();
    let edges: Vec<_> = names.windows(2).map(|pair| project_fake::edge(pair[0], pair[1], Value::Null, 1)).collect();
    let files = [project_fake::record(path, shared_model::Language::Typescript, source, nodes.len() as u32)];
    let rows = graph_data::StoreBatch { files: &files, nodes: &nodes, edges: &edges, references: &[] };
    let mut project = FakeProject::seeded(format!("/{label}"), &rows, 1, true).unwrap();
    project.put(path, source);
    Arc::new(project)
}

fn json(args: &[&str], project: &Arc<FakeProject>) -> Value {
    let (status, out, err) = run(args, project);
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
    let value = json(&["--format", "json", TASK[0], TASK[1], TASK[2]], &dir);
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
    let mut dir = indexed("context-stale");
    Arc::get_mut(&mut dir).unwrap().put("src/auth.ts", "export function changed() {}\n");
    let value = json(&["--format", "json", TASK[0], TASK[1], TASK[2]], &dir);
    assert_eq!(keys(&value).last().copied(), Some("staleFiles"));
    assert_eq!(value["staleFiles"], serde_json::json!(["src/auth.ts"]));
    let (status, out, err) = run(TASK, &dir);
    assert_eq!((status, err.as_str()), (0, ""));
    assert!(out.ends_with("\n\nStale: src/auth.ts\nIndex: no revision write 1\n"), "{out}");
}

#[test]
fn rit_max_nodes_one_bounds_the_symbol_set() {
    let dir = indexed("context-max-one");
    let value = json(&["--format", "json", "--max-nodes", "1", TASK[0], TASK[1], TASK[2]], &dir);
    assert_eq!(value["nodes"].as_array().unwrap().len(), 1);
}

#[test]
fn rit_no_code_omits_blocks_but_preserves_nodes() {
    let dir = indexed("context-no-code");
    let value = json(&["--format", "json", "--max-nodes", "8", "--no-code", TASK[0], TASK[1], TASK[2]], &dir);
    assert_eq!(value["codeBlocks"], serde_json::json!([]));
    assert!(!value["nodes"].as_array().unwrap().is_empty());
}
#[path = "context_markdown.rs"]
mod context_markdown;
