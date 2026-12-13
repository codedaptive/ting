//! Final file order and measured selection-stage counts for the observational diagnostic.
use crate::ExploreFileGroup;
pub struct RankedExplore {
    pub files: Vec<ExploreFileGroup>,
    pub peripheral: Vec<ExploreFileGroup>,
    pub grouped: usize,
    pub past_low_value: usize,
    pub past_floor: usize,
    pub score_floor: f64,
    pub max_graph: f64,
    pub gate_applied: bool,
}
