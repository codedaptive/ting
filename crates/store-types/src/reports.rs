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

/// The counts of one resolve batch, one per step it runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResolveBatchReport {
    /// What writing the batch's edges did, as `Store::write_batch` reports it.
    pub written: BatchReport,
    /// References removed by row id, as `Store::delete_references_by_row_id` counts them.
    pub deleted: usize,
    /// References marked failed, as `Store::park_references` counts them.
    pub parked: usize,
}
