//! An overrunning section is paid first from its header: `Some(limit)` is the length the header may list names up to (the length the file was funded for); `None` when the section fits.
use crate::section_cost;
pub fn overrun_header_limit(
    header: &str,
    body: &str,
    language: usize,
    remaining_render: usize,
    overhead: impl FnOnce() -> usize,
) -> Option<usize> {
    (section_cost(header, body, language) > remaining_render).then(|| overhead().saturating_sub(2 + language + 11))
}
