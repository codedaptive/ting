//! Intended source split into new and provably held spans.
use tool_explore_session::ExploreLineRange;
#[derive(Debug, PartialEq, Eq)]
pub struct RangeDedup {
    pub emit: Vec<ExploreLineRange>,
    pub covered: Vec<ExploreLineRange>,
}
