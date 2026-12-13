//! `capture_name_end`: the fork's lazy capture-name end and lookahead `(?=\s|-?%\}|$)`.

use ::source_files::js::is_js_space;
use super::TagOccurrence;

/// The name's exclusive end in `view`, or None when the capture match fails the fork's lookahead. The regex crate
/// has no lookahead, so the name is matched greedily and checked here. Inside a `[\w-]` run the lookahead can hold
/// only before a final `-%}`: the fork's lazy bare match leaves that trim marker out of the name and full match.
/// Quoted names retain their whole group; the lookahead is checked after the closing quote.
pub(crate) fn capture_name_end(view: &[u8], occurrence: &TagOccurrence) -> Option<usize> {
    let m = occurrence.index + occurrence.len;
    let &(_, end) = occurrence.groups.iter().skip(1).flatten().next()?;
    if m >= occurrence.text_end {
        return Some(end);
    }
    let rest = &view[m..occurrence.text_end];
    if occurrence.groups[3].is_some() && view[m - 1] == b'-' && rest.starts_with(b"%}") {
        return Some(m - 1);
    }
    (is_js_space(rest[0]) || rest.starts_with(b"%}") || rest.starts_with(b"-%}")).then_some(end)
}
