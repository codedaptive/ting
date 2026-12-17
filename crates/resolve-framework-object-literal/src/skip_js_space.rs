//! `skip_js_space`: past a run of JavaScript `\s`, by byte offset.

use shared_text::is_js_whitespace as is_js_space;

/// The byte offset past the JavaScript whitespace at `p` in `t` (`p` itself when there is none, or when `p` is not on
/// a char boundary: a char's later bytes are never whitespace).
pub fn skip_js_space(t: &str, mut p: usize) -> usize {
    while let Some(c) = t
        .get(p..)
        .and_then(|rest| rest.chars().next())
        .filter(|&c| is_js_space(c))
    {
        p += c.len_utf8();
    }
    p
}
