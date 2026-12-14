//! `SymbolsInTool`: the server's `symbols_in` tool (Xiu's A2).

use tool_support_registry::ProjectTool;

/// Serves `answer_symbols_in` through project admission. A session call lends the session's fresh-sync handle so a
/// stale file is caught up before the answer (server spec rule 36); a bare call has none and answers stale.
pub struct SymbolsInTool {
    pub project: ProjectTool,
}
