//! Replace only sizeable proven-held runs, never uncertain slivers.
use crate::{intersect_range, subtract_range, RangeDedup};
use tool_explore_session::ExploreLineRange;
pub fn dedupe_range(range: ExploreLineRange, served: &[ExploreLineRange], min_covered: u32) -> RangeDedup {
    let covered: Vec<_> = intersect_range(range, served)
        .into_iter()
        .filter(|r| u64::from(r.end) - u64::from(r.start) + 1 >= u64::from(min_covered))
        .collect();
    if covered.is_empty() {
        return RangeDedup { emit: vec![range], covered };
    }
    RangeDedup { emit: subtract_range(range, &covered), covered }
}
