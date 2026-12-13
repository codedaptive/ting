//! `handle_orphans`: one `orphans` call on an opened project (fork index.ts `orphansToolHandler`).

use super::{orphans_text, read_orphans_args};
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Port of extension.ts `orphansTool.handle` and index.ts `orphansToolHandler`: inputs of the wrong type and every
/// check `run_orphans` answers with guidance (no base, unknown ref, no merge base, stale index, a search that cannot
/// run) are success-shaped text, never an error (the fork's "errors teach abandonment"); guidance given after the index
/// was read (stale index, a search that cannot run) ends, in text, with its completeness line (`May be missing edges:`,
/// with the `not-run` reason saying why its query did not run), then its `Stale:` and `Index:` lines, or with `format`
/// json is the JSON object of `message`, `completeness`, `indexState` and `staleFiles`; a refusal before the read has
/// none of these.
/// An index layer not caught up over its base's new revision answers (`orphans_text`) the catch-up guidance with its
/// `not-run` completeness, in the same two forms. Only a failed store read that is not a stale layer (`orphans_text`'s
/// `Err`) is a tool failure. The worktree notice is the caller's
/// (`_mismatch` is unread).
pub fn handle_orphans(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let orphans_args = match read_orphans_args(args) {
        Ok(orphans_args) => orphans_args,
        Err(guidance) => return ToolResult::text(guidance),
    };
    match orphans_text(project, &orphans_args) {
        Ok(text) => ToolResult::text(text),
        Err(error) => tool_failure(&error.to_string()),
    }
}
