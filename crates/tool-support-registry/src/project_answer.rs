//! `ProjectAnswer`: a tool handler's shape.

use tool_protocol::ProjectHandle;
use serde_json::{Map, Value};

use repo_state_worktrees::WorktreeIndexMismatch;
use tool_protocol::ToolResult;

/// A handler: the answer from the open project, the call's arguments with trusted session focus injected by
/// `ProjectTool::call_with_answer` or `call_with_session_answer`, and the worktree mismatch (`handle_status` prints it; most handlers leave it to `ProjectTool`).
pub type ProjectAnswer = fn(&dyn ProjectHandle, &Map<String, Value>, Option<&WorktreeIndexMismatch>) -> ToolResult;
