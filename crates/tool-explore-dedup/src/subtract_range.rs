//! The parts of a source range not proven held.
use crate::merge_ranges;
use tool_explore_session::ExploreLineRange;
pub fn subtract_range(range: ExploreLineRange, cut: &[ExploreLineRange]) -> Vec<ExploreLineRange> {
    let mut cursor = u64::from(range.start);
    let end = u64::from(range.end);
    let mut out = Vec::new();
    for c in merge_ranges(cut) {
        if u64::from(c.end) < cursor {
            continue;
        }
        if u64::from(c.start) > end {
            break;
        }
        if u64::from(c.start) > cursor {
            out.push(ExploreLineRange { start: cursor as u32, end: (c.start - 1).min(range.end) });
        }
        cursor = cursor.max(u64::from(c.end) + 1);
        if cursor > end {
            break;
        }
    }
    if cursor <= end {
        out.push(ExploreLineRange { start: cursor as u32, end: range.end });
    }
    out
}
