//! `StoreResolution`: what one `resolve_store_references` run did.

use ::resolve_base_model::types::ResolutionStats;
use graph_data::GraphCounts;

/// The counts of a store resolution run.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoreResolution {
    /// References tried, resolved and not, and the resolved ones per `ResolvedBy` text, summed over the batches.
    pub stats: ResolutionStats,
    /// Edges the store wrote.
    pub edges: usize,
    /// Edges not written because the store already held the same one (source, target, kind, line, column): the
    /// first edge wins, as the fork's `INSERT OR IGNORE`.
    pub duplicate_edges: usize,
    /// Edges not written because the store holds no node at one of their ends (the fork's `insertEdges` filter).
    pub dropped_edges: usize,
    /// Resolved references whose rows were deleted.
    pub deleted: usize,
    /// References parked as failed.
    pub parked: usize,
    /// The index's sizes after the run.
    pub counts: GraphCounts,
}
