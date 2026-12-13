use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::anchor::index_root_admission;
use ::server_core::anchor::nearest_index_root_in;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::error_result;
use ::tool_support::handlers::OPEN_FAILURE_GUIDANCE;
use ::tool_support::project::with_indexed_project;
use ::tool_support::project::IndexedProject;
use ::tool_support::registry::call_data_folder;
use ::tool_support::registry::refuse_sensitive_path;
use serde_json::{Map, Value};
use super::handle_grep;

/// Validate the selected index before opening it in the request's data folder.
/// A refusal from the selected root keeps the validator's message verbatim.
pub fn answer_from_nearest(
    call: &ToolCall,
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    cli_index_root: Option<&std::path::Path>,
    cli_folder: Option<&str>,
    validate: impl Fn(&std::path::Path) -> Option<String>,
) -> ToolResult {
    let folder = call_data_folder(cli_index_root, cli_folder);
    let nearest = match cli_index_root {
        Some(root) => Some(root.to_path_buf()),
        None => nearest_index_root_in(&call.project_path, folder.as_deref()),
    };
    // Fork src/extensions/queries/grep/grep-mcp.ts:42-51, :78-79: a refusal of the chosen root
    // (the CLI-chosen root when set, else the nearest root) reached after shared admission is
    // an error with no "Error: " prefix.
    if let Some(message) = refuse_sensitive_path(&call.project_path, nearest.as_deref(), validate) {
        return ToolResult {
            is_error: true,
            ..ToolResult::text(message)
        };
    }
    let Some(nearest) = nearest else {
        return handle_grep(project, args, mismatch);
    };
    if nearest.canonicalize().unwrap_or_else(|_| nearest.clone())
        == project
            .root()
            .canonicalize()
            .unwrap_or_else(|_| project.root().to_path_buf())
    {
        return handle_grep(project, args, mismatch);
    }
    if let Some(refusal) = index_root_admission(&call.anchor, &nearest) {
        return ToolResult::text(refusal);
    }
    let handle = match call.projects.open_in(&nearest, folder.as_deref()) {
        Ok(handle) => handle,
        Err(message) => return error_result(&format!("{message}{OPEN_FAILURE_GUIDANCE}")),
    };
    with_indexed_project(handle.as_ref(), |project| handle_grep(project, args, mismatch))
        .unwrap_or_else(|| error_result(&format!(
            "the project at {} is not an indexed project: the server's table was not given open_indexed_project",
            nearest.display()
        )))
}
