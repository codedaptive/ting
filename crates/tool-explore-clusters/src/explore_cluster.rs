//! Nearby ranges are selected as a cluster, but oversized clusters shrink by whole member first.
use crate::ExploreRange;
#[derive(Clone)]
pub(crate) struct ExploreCluster {
    pub start: u32,
    pub end: u32,
    pub symbols: Vec<String>,
    pub score: f64,
    pub max_importance: f64,
    pub has_spine: bool,
    pub spine_call_line: Option<u32>,
    pub members: Vec<ExploreRange>,
}
