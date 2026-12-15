//! JavaScript's `String.prototype.trim` on hook text.

use crate::is_js_whitespace;

/// Strip JavaScript whitespace at both ends, including the byte order mark.
pub fn js_trimmed(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

/// Whether `text` is one or more of JavaScript's `\w` (an ASCII letter, digit or `_`).
pub fn is_js_word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
