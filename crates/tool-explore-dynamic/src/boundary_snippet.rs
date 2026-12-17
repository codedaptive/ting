//! The original complete source line at a dispatch site, trimmed and capped for display.
use shared_text::is_js_whitespace;
use search_text::js_length;
pub(super) fn boundary_snippet(text: &str, index: usize) -> String {
    let Some(before) = text.get(..index) else {
        return String::new();
    };
    let start = before.rfind('\n').map_or(0, |at| at + 1);
    let Some(tail) = text.get(index..) else {
        return String::new();
    };
    let end = tail.find('\n').map_or(text.len(), |at| index + at);
    let line = text[start..end].trim_matches(is_js_whitespace);
    if js_length(line) > 120 {
        format!("{}...", ::shared_text::utf16_prefix(line, 117))
    } else {
        line.into()
    }
}
