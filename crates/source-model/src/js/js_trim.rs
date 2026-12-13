//! `js_trim`: JavaScript's `String.prototype.trim`, on a `js_view` slice.

use super::is_js_space;

/// `text` without its leading and trailing JavaScript whitespace (`is_js_space`, so `\r` and the non-ASCII spaces
/// go too).
pub fn js_trim(text: &[u8]) -> &[u8] {
    let start = text.iter().position(|&b| !is_js_space(b)).unwrap_or(text.len());
    let end = text.iter().rposition(|&b| !is_js_space(b)).map_or(start, |i| i + 1);
    &text[start..end]
}
