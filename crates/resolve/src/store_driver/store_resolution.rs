use ::resolve_base::types::ResolutionStats;
use ::store::GraphCounts;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoreResolution {
    pub stats: ResolutionStats,
    pub edges: usize,
    pub duplicate_edges: usize,
    pub dropped_edges: usize,
    pub deleted: usize,
    pub parked: usize,
    pub counts: GraphCounts,
    pub stopped: bool,
}
