//! Trust history only when content identity is proved.
use crate::merge_ranges;
use tool_explore_session::{ExploreLineRange, ExploreProjectState};
pub fn served_ranges_for_file(
    prior: Option<&ExploreProjectState>,
    path: &str,
    fingerprint: &str,
) -> Vec<ExploreLineRange> {
    let Some(prior) = prior.filter(|_| !fingerprint.is_empty()) else {
        return Vec::new();
    };
    let ranges: Vec<_> = prior
        .calls
        .iter()
        .flat_map(|c| &c.emission.files)
        .filter(|f| f.path == path && f.fingerprint.as_deref() == Some(fingerprint))
        .flat_map(|f| f.ranges.iter().copied())
        .collect();
    merge_ranges(&ranges)
}
