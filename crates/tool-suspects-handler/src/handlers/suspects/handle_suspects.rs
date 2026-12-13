//! `handle_suspects`: answer `suspects`.

use super::{parse_suspects_args, suspects_parts::suspects_parts, SuspectsFormat};
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::{answer_in_one_state, answer_json_in_one_state};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Port of extension.ts `suspectsTool.handle`: a refused argument is success-shaped guidance, never an error (the
/// fork's "errors teach abandonment"), given before any read with no index state; only a failed store read, other than for a
/// stale layer (`stale_layer_answer`'s guidance), is a tool failure. The report is `suspects_parts` read in one state of the index (SPEC-codegraph-server rules 53 and
/// 54). As text (`answer_in_one_state`) it is followed by a blank line, a `Stale: <path>` line for each file the
/// shown suspects name that differs on disk and the `Index:` lines of the state read. As JSON
/// (`answer_json_in_one_state`) the object also carries `indexState`, and `staleFiles` when any of those files is
/// stale. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_suspects(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let checked = match parse_suspects_args(args) {
        Ok(checked) => checked,
        Err(guidance) => return ToolResult::text(guidance),
    };
    match checked.format {
        SuspectsFormat::Text => answer_in_one_state(project, |p| suspects_parts(p, &checked)),
        SuspectsFormat::Json => answer_json_in_one_state(project, |p| suspects_parts(p, &checked)),
    }
}
