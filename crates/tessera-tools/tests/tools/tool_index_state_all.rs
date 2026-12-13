//! Index-state text and JSON answers and stale-source behavior through the tools' public handlers.

use serde_json::{json, Value};
use server_core::protocol::ToolResult;
use tool_explore::handlers::explore::handle_explore::handle_explore;
use tool_grep::handlers::grep::handle_grep::handle_grep;
use tool_nav::handlers::files::handle_files::handle_files;
use tool_nav::handlers::search::handle_search::handle_search;
use tool_node::handlers::node::handle_node::handle_node;
use tool_support::project::IndexedProject;

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

const SOURCE: &str = "pub fn target() { let marker = 7; }\n";
const OTHER: &str = "pub fn unrelated() { let other = 7; }\n";

fn repo(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/lib.rs", SOURCE), ("src/other.rs", OTHER)])
}

/// The repository the answers that edit nothing share, indexed once.
fn shared_repo() -> &'static IndexedRepo {
    IndexedRepo::shared("index-state-all", &[("src/lib.rs", SOURCE), ("src/other.rs", OTHER)])
}

fn stale(repo: &IndexedRepo, path: &str, original: &str) {
    stale_at(repo.root(), path, original);
}

fn stale_at(root: &std::path::Path, path: &str, original: &str) {
    let path = root.join(path);
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    let changed = original.replace("= 7", "= 8");
    assert_eq!(original.len(), changed.len());
    std::fs::write(&path, changed).unwrap();
    std::fs::OpenOptions::new().write(true).open(path).unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(modified)).unwrap();
}

fn call(project: &IndexedProject, tool: &str, args: Value) -> ToolResult {
    let args = args.as_object().unwrap();
    match tool {
        "files" => handle_files(project, args, None),
        "search" => handle_search(project, args, None),
        "grep" => handle_grep(project, args, None),
        "node" => handle_node(project, args, None),
        "explore" => handle_explore(project, args, None),
        _ => panic!("unknown tool {tool}"),
    }
}

mod zit_index_state_all_answers_end_with_index_lines;

fn zit_index_state_grep_json_missing_scope() {
    let repo = shared_repo();
    let result = call(&repo.project(), "grep", json!({"pattern":"marker", "json":true, "in":"missing"}));
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    let parsed = serde_json::from_str::<Value>(text);
    assert!(parsed.is_ok(), "expected JSON object, got: {text}");
    let value = parsed.unwrap();
    assert!(value["message"].as_str().unwrap().contains("nothing indexed under"));
    assert_eq!(value["indexState"], json!([{"folder":repo.root(), "revision":null, "writes":1}]));
    assert_eq!(value.as_object().unwrap().len(), 2, "{text}");
    assert!(value.get("completeness").is_none(), "{text}");
    assert!(value.get("staleFiles").is_none(), "{text}");
    assert!(text.starts_with("{\n  \"message\": "), "{text}");
    assert!(text.ends_with('}'), "{text}");
}

mod zit_index_state_all_refusals_have_no_index_line;

mod zit_index_state_all_stale_used_files_are_listed;

mod zit_index_state_all_stale_source_is_left_out;

mod zit_index_state_json_answers;

mod zit_index_state_blast_answers;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_index_state_grep_json_missing_scope,
    );
    zit_index_state_all_answers_end_with_index_lines::cases(cases);
    zit_index_state_all_refusals_have_no_index_line::cases(cases);
    zit_index_state_all_stale_used_files_are_listed::cases(cases);
    zit_index_state_all_stale_source_is_left_out::cases(cases);
    zit_index_state_json_answers::cases(cases);
    zit_index_state_blast_answers::cases(cases);
}
