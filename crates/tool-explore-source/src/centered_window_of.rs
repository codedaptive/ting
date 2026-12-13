//! Retain the focus line even if it exceeds room; grow below and above it only while added lines fit.
use crate::{source_line_cost, SourceView};
use tool_explore_session::ExploreLineRange;
pub fn centered_window_of(
    view: &SourceView<'_>,
    line: u32,
    lo: u32,
    hi: u32,
    room: usize,
) -> Option<ExploreLineRange> {
    let hi = hi.min(view.line_count());
    if line < lo.max(1) || line > hi {
        return None;
    }
    let (mut start, mut end) = (line, line);
    let mut chars = source_line_cost(view, line);
    loop {
        let mut grown = false;
        if end < hi && chars.saturating_add(source_line_cost(view, end + 1)) <= room {
            end += 1;
            chars += source_line_cost(view, end);
            grown = true;
        }
        if start > lo.max(1) && chars.saturating_add(source_line_cost(view, start - 1)) <= room {
            start -= 1;
            chars += source_line_cost(view, start);
            grown = true;
        }
        if !grown {
            break;
        }
    }
    Some(ExploreLineRange { start, end })
}
