//! `OrphanedByTool`: the server's `orphaned_by` tool (Xiu's B3).
//!
//! A plain struct, so it has no test; its `Tool` methods are in orphaned_by_tool_call.rs.

use ::tool_support::registry::ProjectTool;

/// Serves `answer_orphaned_by` through project admission. A session call lends the session's fresh-sync handle so a
/// stale file is caught up before the answer (server spec rules 36 and 57); a bare call has none and answers stale.
pub struct OrphanedByTool {
    pub project: ProjectTool,
}
