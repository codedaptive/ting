//! JavaScript's `String.prototype.trim` on hook text.

use ::extract_base::is_js_whitespace;

pub(super) fn js_trimmed(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}
