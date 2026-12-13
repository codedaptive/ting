//! Dedup before size decisions, then shrink whole members and bound the resulting source on whole lines.
use crate::{
    cluster_focus_lines, note_cut_bodies, section_ranges_of, shrink_cluster, ClusterPlan, ExploreCluster,
};
use search::search::js_length;
use tool_explore_parts::{bare_section_text, dedupe_source_parts, ClusterRender};
use tool_explore_source::window_to_ceiling;
pub(crate) fn render_cluster(
    plan: &ClusterPlan<'_>,
    c: &ExploreCluster,
    cap: usize,
    ceiling: usize,
    incidental_cap: Option<usize>,
) -> ClusterRender {
    let base_parts = section_ranges_of(plan, c.start, c.end)
        .into_iter()
        .filter_map(|r| plan.view.render(r))
        .collect::<Vec<_>>();
    let base = dedupe_source_parts(&plan.view, &base_parts, &plan.served);
    let guard = if c.members.iter().any(|r| r.importance >= 9.0 || r.spine) {
        Some(incidental_cap.unwrap_or(usize::MAX).min(ceiling))
    } else {
        incidental_cap
    };
    let windowed = plan.oversize.iter().any(|g| g.start >= c.start && g.end <= c.end);
    let mut result = if js_length(&bare_section_text(&base.parts)) <= cap.min(guard.unwrap_or(usize::MAX)) {
        ClusterRender { shrunk: windowed, ..base }
    } else if let Some(parts) = shrink_cluster(plan, c, cap, guard) {
        ClusterRender { shrunk: true, ..dedupe_source_parts(&plan.view, &parts, &plan.served) }
    } else {
        ClusterRender { shrunk: windowed, ..base }
    };
    if js_length(&bare_section_text(&result.parts)) > ceiling {
        let focus = cluster_focus_lines(plan, c);
        let windowed = window_to_ceiling(&plan.view, &result.parts, ceiling, &focus);
        result.parts = note_cut_bodies(plan, &windowed, &result.parts, c, &focus);
        result.shrunk = true;
    }
    result
}
