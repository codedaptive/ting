//! `SymbolTool`: the server's `symbol` tool (Xiu's A1).

use tool_support_registry::ProjectTool;

/// Serves `answer_symbol` through project admission. A session call lends the session's fresh-sync handle so a
/// stale file is caught up before the answer (server spec rule 36); a bare call has none and answers stale.
pub struct SymbolTool {
    pub project: ProjectTool,
}
