//! Re-merge selected whole members and only then add context padding and spine windows.
use crate::{section_ranges_of, ClusterPlan, ExploreRange};
use tool_explore_session::ExploreLineRange;
use tool_explore_source::SourcePart;
pub(crate) fn parts_of_members(plan: &ClusterPlan<'_>, members: &[ExploreRange]) -> Vec<SourcePart> {
    let mut members = members.iter().collect::<Vec<_>>();
    members.sort_by_key(|r| r.start);
    let mut merged: Vec<ExploreLineRange> = Vec::new();
    for r in members {
        if let Some(last) = merged.last_mut().filter(|last| r.start <= last.end.saturating_add(plan.gap)) {
            last.end = last.end.max(r.end);
        } else {
            merged.push(ExploreLineRange { start: r.start, end: r.end });
        }
    }
    merged
        .into_iter()
        .flat_map(|r| section_ranges_of(plan, r.start, r.end))
        .filter_map(|r| plan.view.render(r))
        .collect()
}
