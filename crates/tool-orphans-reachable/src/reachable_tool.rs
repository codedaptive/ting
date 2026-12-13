//! `ReachableTool`: the server's `reachable` tool (Xiu's B2).
//!
//! A plain struct, so it has no test; its `Tool` methods are in reachable_tool_call.rs.

use ::tool_support::registry::ProjectTool;

/// Serves `answer_reachable` through project admission. A session call lends the session's fresh-sync handle so a
/// stale file is caught up before the answer (server spec rules 36 and 57); a bare call has none.
pub struct ReachableTool {
    pub project: ProjectTool,
}
