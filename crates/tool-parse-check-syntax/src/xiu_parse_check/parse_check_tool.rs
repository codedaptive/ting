//! `ParseCheckTool`: the server's `parse_check` tool (Xiu's A3).

/// Serves `handle_parse_check`. It opens no project and answers from no index: it probes for an index only to pick
/// the root, reads that root's ccting.json language mappings, and writes nothing of its own.
pub struct ParseCheckTool<S>(pub S);
