//! `CallersTool`: the server's `callers` tool.
//! No sibling test: it is a data holder whose `Tool` methods need a real indexed project. The callers rows of
//! crates/ccting/tests/tools/tool_tokens_saved_*.rs prove it.

use ::tool_support::registry::ProjectTool;

/// Serves `callers` through project admission. A session call carries the answer's tokens-saved estimate
/// (`ProjectTool::call_with_saved_answer`; server spec rules 24-28): the line on a text answer, the `saved` object on
/// a JSON one. A bare call answers without it (`project.call`).
pub struct CallersTool {
    pub project: ProjectTool,
}
