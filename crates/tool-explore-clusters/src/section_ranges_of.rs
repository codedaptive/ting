//! Padding applies to plain source edges, never beyond an oversize body's elided tail.
use crate::{spine_window_of, ClusterPlan};
use tool_explore_session::ExploreLineRange;
pub(crate) fn section_ranges_of(plan: &ClusterPlan<'_>, start: u32, end: u32) -> Vec<ExploreLineRange> {
    let mut spans: Vec<(ExploreLineRange, bool)> = Vec::new();
    let mut cursor = u64::from(start);
    for g in &plan.oversize {
        if u64::from(g.start) < cursor || g.start < start || g.end > end {
            continue;
        }
        if u64::from(g.start) > cursor {
            spans.push((ExploreLineRange { start: cursor as u32, end: g.start - 1 }, true));
        }
        spans.extend(spine_window_of(g).into_iter().map(|r| (r, false)));
        cursor = u64::from(g.end) + 1;
    }
    if cursor <= u64::from(end) {
        spans.push((ExploreLineRange { start: cursor as u32, end }, true));
    }
    if let Some((r, true)) = spans.first_mut() {
        r.start = r.start.saturating_sub(3).max(1);
    }
    if let Some((r, true)) = spans.last_mut() {
        r.end = r.end.saturating_add(3).min(plan.view.line_count());
    }
    let mut merged: Vec<ExploreLineRange> = Vec::new();
    for (r, _) in spans {
        if let Some(last) = merged.last_mut().filter(|last| r.start <= last.end.saturating_add(1)) {
            last.end = last.end.max(r.end);
        } else {
            merged.push(r);
        }
    }
    merged
}
