//! `handle_inline_check`: C3's answer for a caller with no fresh-sync handle.
//!
//! No sibling test: it only calls `answer_inline_check`, which `zit_xiu_inline_check_rust` and its siblings in
//! crates/tessera/tests/tools/xiu_inline_check.rs prove. crates/tessera/tests/server/xiu_part_c.rs reaches it
//! through the tool registry.

use super::answer_inline_check;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_inline_check` with no handle, the shape `ProjectTool` serves: a stale file is not caught up, so a stale
/// call site's file is listed stale and its call sites are left out.
pub fn handle_inline_check(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_inline_check(project, args, None)
}
