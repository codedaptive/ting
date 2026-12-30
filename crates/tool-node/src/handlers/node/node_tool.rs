//! `NodeTool`: the server's `node` tool.
//! No sibling test: it is a data holder whose `Tool` methods need a real indexed project. The node rows of
//! crates/ccting/tests/tools/tool_stale_catch_up.rs prove it.

use ::tool_support::registry::ProjectTool;

/// Serves `node` through project admission. A session call lends the session's fresh-sync handle so a
/// stale file is caught up before the answer (`handle_node_in_session`; server spec rules 36 and 55), and the answer
/// carries its tokens-saved estimate over the files it used (`ProjectTool::call_with_saved_answer`; rules 24-28); a
/// bare call has neither and answers stale (`project.answer`).
pub struct NodeTool {
    pub project: ProjectTool,
}
