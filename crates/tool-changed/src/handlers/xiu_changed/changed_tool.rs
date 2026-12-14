//! `ChangedTool`: the server's `changed` tool (Xiu's A4).

use tool_support_registry::ProjectTool;

/// Serves `answer_changed` through project admission. A session call lends the session's fresh-sync handle, whose
/// builder re-reads the accepted paths (server spec rule 38); a bare call has none and answers that no builder runs.
pub struct ChangedTool {
    pub project: ProjectTool,
}
