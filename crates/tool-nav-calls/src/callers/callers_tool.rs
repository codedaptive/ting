//! `CallersTool`: the server's `callers` tool.

use ::tool_support::registry::ProjectTool;

/// Serves `callers` through project admission. A session call carries the answer's tokens-saved estimate
/// (`ProjectTool::call_with_saved_answer`; server spec rules 24-28): the line on a text answer, the `saved` object on
/// a JSON one. A bare call answers without it (`project.call`).
pub struct CallersTool {
    pub project: ProjectTool,
}
