use crate::LayerId;

/// The sizes of the index (the counts of the fork's `getStats` and `getUnresolvedReferencesCount`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GraphCounts {
    /// Nodes.
    pub nodes: usize,
    /// Edges.
    pub edges: usize,
    /// File records.
    pub files: usize,
    /// Unresolved references still pending (not parked as failed).
    pub pending_references: usize,
}

/// Store-owned ranking/filtering result consumed directly by explore, without tools-side re-ranking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DominantFileResult {
    pub file_path: String,
    pub edge_count: usize,
    /// 0 when there is no second useful file; otherwise its full count, including one below the 20-edge floor.
    pub next_edge_count: usize,
}

/// What an index's own metadata shows about its last job (server spec rule 56), read per store by `Store::completion`
/// and `Store::own_completion`; a stack's folded answer by `LayeredStore::completion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexCompletion {
    /// No incomplete mark and a write count recorded: its last job finished.
    Complete,
    /// The incomplete mark is set: a job started and has not finished, because it is still running or was cut short.
    Incomplete,
    /// Neither a write count nor a mark: no finished job is recorded on this index and none is marked as started; either
    /// never indexed or made before rule 56. Nothing shows whether its last job finished, so it is not complete, and an
    /// answer from it gives `incomplete-index`.
    Unrecorded,
}

/// What one layer of the index showed about its state when an answer was read from it (server spec rules 52 to 54).
/// `StateRead` carries one per layer, so an answer can say which state of which layer it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerState<Id = LayerId> {
    /// The layer: its database file.
    pub layer: Id,
    /// The version-control revision the layer records under `INDEXED_AT_COMMIT_KEY`, as stored; `None` when none was
    /// ever recorded. The index writes it empty while a full write is in flight.
    pub recorded_revision: Option<String>,
    /// The layer's write count (`Store::write_count`).
    pub writes: u64,
    /// Whether the layer's last job finished (`Store::completion`).
    pub completion: IndexCompletion,
}
