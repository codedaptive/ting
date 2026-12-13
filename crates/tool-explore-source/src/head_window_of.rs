//! Longest whole-line prefix within room, allowing min_lines to exceed room so callers can retain readable source.
use crate::{source_line_cost, SourceView};
use tool_explore_session::ExploreLineRange;
pub fn head_window_of(
    view: &SourceView<'_>,
    range: ExploreLineRange,
    room: usize,
    min_lines: usize,
) -> Option<ExploreLineRange> {
    if range.start == 0 || range.start > view.line_count() || range.end < range.start {
        return None;
    }
    let mut end = range.start - 1;
    let mut chars = 0usize;
    for line in range.start..=range.end.min(view.line_count()) {
        let cost = source_line_cost(view, line);
        if chars.saturating_add(cost) > room && (u64::from(end) + 1 - u64::from(range.start)) as usize >= min_lines
        {
            break;
        }
        chars = chars.saturating_add(cost);
        end = line;
    }
    (end >= range.start).then_some(ExploreLineRange { start: range.start, end })
}
