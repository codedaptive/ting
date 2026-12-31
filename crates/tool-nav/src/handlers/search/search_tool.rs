//! `SearchTool`: the server's `search` tool.
//! No sibling test: it is a data holder whose `Tool` methods need a real indexed project. The search rows of
//! crates/ccting/tests/tools/tool_tokens_saved_*.rs prove it.

use ::tool_support::registry::ProjectTool;

/// Serves `search` through project admission. A session call carries the answer's tokens-saved estimate
/// (`ProjectTool::call_with_saved_answer`; server spec rules 24-28); a bare call answers without it (`project.call`).
pub struct SearchTool {
    pub project: ProjectTool,
}
