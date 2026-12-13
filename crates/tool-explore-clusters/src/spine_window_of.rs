//! An oversize spine body keeps its definition head plus the recorded next-hop call window.
use crate::ExploreRange;
use tool_explore_session::ExploreLineRange;
use tool_explore_source::SPINE_WINDOW;
pub(crate) fn spine_window_of(g: &ExploreRange) -> Vec<ExploreLineRange> {
    let Some(call) = g.spine_call_line else {
        return vec![ExploreLineRange { start: g.start, end: g.end }];
    };
    let start = g.start.max(call.saturating_sub(SPINE_WINDOW));
    let end = g.end.min(call.saturating_add(SPINE_WINDOW));
    let head_end = g.start.saturating_add(4).min(start.saturating_sub(2));
    if head_end >= g.start {
        vec![ExploreLineRange { start: g.start, end: head_end }, ExploreLineRange { start, end }]
    } else {
        vec![ExploreLineRange { start, end }]
    }
}
