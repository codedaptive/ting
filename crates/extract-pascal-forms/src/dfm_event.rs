//! `dfm_event`: the fork's event-binding pattern (`dfm-extractor.ts` `eventPattern`).

use super::space_end;
use ::source_files::js::word_end;
use std::ops::Range;

/// The handler name offsets of a DFM line (a `js_view`) that `/^\s*(On\w+)\s*=\s*(\w+)\s*$/` matches, such as
/// `OnClick = Button1Click`, or None. Without the `m` flag `$` is the end of the line, so only whitespace (a `\r`
/// included) may follow the handler. As in `dfm_object`, the disjoint classes make one forward scan exact.
pub(crate) fn dfm_event(line: &[u8]) -> Option<Range<usize>> {
    let at = space_end(line, 0);
    if !line[at..].starts_with(b"On") {
        return None;
    }
    let event_end = word_end(line, at + 2);
    let equals = space_end(line, event_end);
    if event_end == at + 2 || line.get(equals) != Some(&b'=') {
        return None;
    }
    let handler_start = space_end(line, equals + 1);
    let handler_end = word_end(line, handler_start);
    (handler_end > handler_start && space_end(line, handler_end) == line.len()).then_some(handler_start..handler_end)
}
