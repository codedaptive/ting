use ::resolve_base::types::{ResolutionStats, ResolvedRef, UnresolvedRef};
use ::shared::Edge;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChunkOut {
    pub resolved: Vec<ResolvedRef>,
    pub unresolved: Vec<UnresolvedRef>,
    pub edges: Vec<Edge>,
    pub type_member_edges: Vec<Edge>,
    pub stats: ResolutionStats,
}
