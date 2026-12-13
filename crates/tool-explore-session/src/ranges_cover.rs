//! Inclusive membership in emitted source ranges.
use crate::ExploreLineRange;
pub fn ranges_cover(ranges: &[ExploreLineRange], line: u32) -> bool {
    ranges.iter().any(|r| line >= r.start && line <= r.end)
}
