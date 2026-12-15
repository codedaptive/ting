//! Store-backed synthesis read state (fork 4fdda779, callback-synthesizer.ts).

use resolve_read_errors::ReadErrors;

use graph_api::IndexRead;

/// Public Store reads for synthesis, with the first read error retained for the write gate (4fdda779).
pub struct StoreSynthesisGraph<'a> {
    pub(crate) store: &'a dyn IndexRead,
    /// Check for failed reads before publishing the synthesized edges.
    pub errors: ReadErrors,
}
