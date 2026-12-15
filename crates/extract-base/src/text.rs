//! JavaScript's `String.prototype.trim` on hook text.

use crate::is_js_whitespace;

/// Strip JavaScript whitespace at both ends, including the byte order mark.
pub fn js_trimmed(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}
