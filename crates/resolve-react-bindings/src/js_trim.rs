//! `js_trim`: JavaScript's `String.prototype.trim`.

use resolve_syntax::is_js_space;

/// `s` without JavaScript whitespace at either end (Rust's `trim` keeps U+FEFF and drops U+0085).
pub fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}
