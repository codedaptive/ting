//! `go_window`: a bounded slice of Go source, safe on any byte range.

/// `code[from..to]` with both ends clamped to the text and moved inward to character boundaries: the fork's
/// `code.slice(from, to)` windows (`src/resolution/name-matcher.ts:3472, 3490, 3519, 3559, 3587, 3673, 3675`), which
/// never split a character here because both ends are clamped to the text and moved inward to character boundaries.
pub fn go_window(code: &str, from: usize, to: usize) -> &str {
    let mut start = from.min(code.len());
    while !code.is_char_boundary(start) {
        start += 1;
    }
    let mut end = to.min(code.len());
    while !code.is_char_boundary(end) {
        end -= 1;
    }
    code.get(start..end).unwrap_or("")
}
