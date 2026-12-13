//! Source-ordered whole parts, with at most the first overrun reduced to a whole-line head.
use crate::{head_window_of, SourcePart, SourceView, BARE_GAP_MARKER, MIN_WINDOW_LINES};
use search::search::js_length;
use tool_explore_session::ExploreLineRange;
pub(super) fn fill_source_parts(
    view: &SourceView<'_>,
    parts: &[SourcePart],
    room: usize,
) -> (Vec<ExploreLineRange>, usize) {
    let mut emit = Vec::new();
    let mut used = 0usize;
    let gap = js_length(BARE_GAP_MARKER);
    for p in parts {
        let join = if emit.is_empty() { 0 } else { gap };
        if used.saturating_add(join).saturating_add(js_length(&p.text)) <= room {
            emit.push(p.range);
            used += join + js_length(&p.text);
            continue;
        }
        let first = emit.is_empty();
        let win = head_window_of(
            view,
            p.range,
            room.saturating_sub(used).saturating_sub(join),
            if first { MIN_WINDOW_LINES } else { 0 },
        );
        if let Some(win) = win.filter(|w| first || (w.end - w.start + 1) as usize >= MIN_WINDOW_LINES) {
            if let Some(part) = view.render(win) {
                emit.push(part.range);
                used += join + js_length(&part.text);
            }
        }
        break;
    }
    (emit, used)
}
