/// The counts of one batch. `nodes_skipped` counts nodes the fork also refuses to store (an empty id, name or file
/// path) and repeats of an id earlier in the same batch (the last one is stored); `duplicate_edges` counts edges
/// already stored.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatchReport {
    /// Nodes stored, new or replacing.
    pub nodes: usize,
    /// Nodes not stored.
    pub nodes_skipped: usize,
    /// Edges stored.
    pub edges: usize,
    /// Edges not stored because the same edge was.
    pub duplicate_edges: usize,
    /// Unresolved references stored.
    pub references: usize,
    /// File records stored, new or replacing.
    pub files: usize,
}

/// The counts of one replace: the nodes the old rows held, and what the new batch wrote.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplaceReport {
    /// Nodes deleted with the replaced files' old rows (their edges, references and records go too, uncounted).
    pub deleted_nodes: usize,
    /// What the new batch wrote, as `Store::write_batch` reports it.
    pub written: BatchReport,
}
