//! Exact member pricing uses source prefix sums, not repeated full body allocation.
const GAP: usize = tool_explore_source::BARE_GAP_MARKER.len();
use crate::{section_ranges_of, ClusterPlan, ExploreRange};
use tool_explore_session::ExploreLineRange;
use tool_explore_source::rendered_span_cost;
pub(crate) fn rendered_members_cost(plan: &ClusterPlan<'_>, members: &[ExploreRange]) -> usize {
    let mut refs = members.iter().collect::<Vec<_>>();
    refs.sort_by_key(|r| r.start);
    let mut merged: Vec<ExploreLineRange> = Vec::new();
    for r in refs {
        if let Some(last) = merged.last_mut().filter(|last| r.start <= last.end.saturating_add(plan.gap)) {
            last.end = last.end.max(r.end);
        } else {
            merged.push(ExploreLineRange { start: r.start, end: r.end });
        }
    }
    merged
        .into_iter()
        .flat_map(|r| section_ranges_of(plan, r.start, r.end))
        .enumerate()
        .map(|(i, r)| rendered_span_cost(&plan.view, r.start, r.end) + if i > 0 { GAP } else { 0 })
        .sum()
}
