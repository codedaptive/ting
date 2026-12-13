//! `trim_js_whitespace`: JavaScript's `String.prototype.trim`.

/// JavaScript's `String.prototype.trim`, with search's `is_js_whitespace` set: strips U+FEFF but not U+0085.
pub fn trim_js_whitespace(text: &str) -> &str {
    text.trim_matches(::search::search::is_js_whitespace)
}
