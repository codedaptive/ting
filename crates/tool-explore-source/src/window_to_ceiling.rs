//! Keep a whole-line prefix and budgeted later-focus windows; the minimum readable head may exceed the ceiling.
use crate::{
    centered_window_of, fill_source_parts, head_window_of, SourcePart, SourceView, BARE_GAP_MARKER,
    MIN_WINDOW_LINES, SPINE_WINDOW,
};
use search::search::js_length;
use tool_explore_session::ExploreLineRange;
pub fn window_to_ceiling(
    view: &SourceView<'_>,
    parts: &[SourcePart],
    ceiling: usize,
    focus_lines: &[u32],
) -> Vec<SourcePart> {
    let mut focus = focus_lines
        .iter()
        .copied()
        .filter(|&line| line > 0 && parts.iter().any(|p| line >= p.range.start && line <= p.range.end))
        .collect::<Vec<_>>();
    focus.sort();
    focus.dedup();
    let (mut emit, mut used) = fill_source_parts(view, parts, ceiling);
    let reached = |ranges: &[ExploreLineRange]| ranges.last().map_or(0, |r| r.end);
    if focus.iter().any(|&line| line > reached(&emit)) {
        (emit, used) = fill_source_parts(view, parts, ceiling * 3 / 5);
    }
    let mut covered = reached(&emit);
    let mut room = ceiling.saturating_sub(used);
    let pending = focus.into_iter().filter(|&line| line > covered).collect::<Vec<_>>();
    let gap = js_length(BARE_GAP_MARKER);
    for (i, &line) in pending.iter().enumerate() {
        if line <= covered {
            continue;
        }
        let share = (room / (pending.len() - i)).saturating_sub(gap);
        if share == 0 {
            continue;
        }
        let Some(host) = parts.iter().find(|p| line >= p.range.start && line <= p.range.end) else {
            continue;
        };
        let lo = host.range.start.max(line.saturating_sub(SPINE_WINDOW)).max(covered.saturating_add(1));
        let hi = host.range.end.min(line.saturating_add(SPINE_WINDOW));
        let Some(win) = centered_window_of(view, line, lo, hi, share)
            .filter(|w| (w.end - w.start + 1) as usize >= MIN_WINDOW_LINES)
        else {
            continue;
        };
        if let Some(part) = view.render(win) {
            let cost = gap + js_length(&part.text);
            emit.push(part.range);
            room = room.saturating_sub(cost);
            covered = win.end;
        }
    }
    if emit.is_empty() {
        if let Some(first) = parts.first().and_then(|p| head_window_of(view, p.range, ceiling, MIN_WINDOW_LINES)) {
            emit.push(first);
        }
    }
    emit.sort_by_key(|r| r.start);
    emit.into_iter().filter_map(|r| view.render(r)).collect()
}
