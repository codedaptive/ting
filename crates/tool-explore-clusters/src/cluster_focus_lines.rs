//! Exact-body sites, next-hop calls and the six most important named definitions survive ceiling windows.
use crate::{ClusterPlan, ExploreCluster, EXACT_IMPORTANCE};
pub(crate) fn cluster_focus_lines(plan: &ClusterPlan<'_>, c: &ExploreCluster) -> Vec<u32> {
    let mut focus = Vec::new();
    if c.max_importance >= EXACT_IMPORTANCE {
        for (range, sites) in &plan.exact_focus {
            if range.start >= c.start && range.end <= c.end {
                focus.extend(sites);
            }
        }
    }
    if let Some(line) = c.spine_call_line {
        focus.push(line);
    }
    let mut named = c.members.iter().filter(|m| m.importance >= 9.0).collect::<Vec<_>>();
    named.sort_by(|a, b| b.importance.total_cmp(&a.importance).then(a.start.cmp(&b.start)));
    focus.extend(named.into_iter().take(6).map(|m| m.start));
    focus
}
