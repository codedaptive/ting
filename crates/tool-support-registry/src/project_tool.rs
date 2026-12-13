//! `ProjectTool`: a handler served as the server's `Tool`.

use serde_json::Value;

use crate::project_answer::ProjectAnswer;

/// One tool that answers from an indexed project: its MCP name and definition, its handler, and whether a borrowed
/// index's one-line notice goes before its answers (every tool but `status`, which prints its own
/// warning). `call_with_answer`, `call_with_session_answer` and `call_with_saved_answer` (which adds the tokens-saved
/// estimate) share the fork's project-admission and execution path
/// with session-aware tool adapters without putting capabilities into arguments; that path runs the `fresh` wait,
/// appends the Checkpoint footer and, to a partial folder's successful answer, the partial-index sign
/// (`append_partial_index_sign`). The staleness banner is not served.
pub struct ProjectTool {
    /// The MCP name.
    pub name: &'static str,
    /// The MCP definition.
    pub definition: fn() -> Value,
    /// The handler.
    pub answer: ProjectAnswer,
    /// Whether answers get `worktree_mismatch_notice` when the index is another working tree's (never on a
    /// CLI-chosen root).
    pub worktree_notice: bool,
}
