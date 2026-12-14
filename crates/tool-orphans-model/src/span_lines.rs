/// The start and end lines of `span`, written `L<start>-L<end>`; `(0, 0)` for any other text.
pub fn span_lines(span: &str) -> (u32, u32) {
    span.strip_prefix('L')
        .and_then(|rest| rest.split_once("-L"))
        .and_then(|(start, end)| Some((number(start)?, number(end)?)))
        .unwrap_or((0, 0))
}

/// A run of ASCII digits as a number (`str::parse` alone would also take a leading `+`).
fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}
