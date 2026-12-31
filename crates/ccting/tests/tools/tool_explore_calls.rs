//! The calls the `tool_explore*` tests make of the registered `explore`: over an `IndexedRepo`, with a
//! session focus or without, and the text of an answer that is not an error.

use serde_json::Value;
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::cli::registry::tool_registry;

use super::indexed_repo::IndexedRepo;

/// The registered `explore` answering `args` for a session whose focus is `focus` (repo-relative
/// directories; empty for none), over `repo`'s index.
pub fn focused_call(repo: &IndexedRepo, focus: &[&str], args: Value) -> ToolResult {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: focus.iter().map(|s| s.to_string()).collect(),
        args,
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    let registry = tool_registry();
    let tool = registry
        .get("explore")
        .expect("explore must be a real registered Tool");
    tool.call(&call).unwrap()
}

/// The text of an answer that is not an error.
pub fn answer_text(result: ToolResult) -> String {
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

/// The text of `explore` answering `args` with no session focus.
pub fn explore(repo: &IndexedRepo, args: Value) -> String {
    answer_text(focused_call(repo, &[], args))
}

/// The text of `explore` answering `args` from a session focused on `focus`.
pub fn explore_focused(repo: &IndexedRepo, focus: &[&str], args: Value) -> String {
    answer_text(focused_call(repo, focus, args))
}
