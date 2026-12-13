//! Unbounded coalescing for range algebra, not retained history.
use tool_explore_session::{coalesce_ranges, ExploreLineRange};
pub fn merge_ranges(ranges: &[ExploreLineRange]) -> Vec<ExploreLineRange> {
    coalesce_ranges(ranges, usize::MAX).0
}
