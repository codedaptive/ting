//! `is_js_space`: JavaScript's regex `\s`.

/// Whether `c` is in JavaScript's `\s`: Unicode White_Space without U+0085, plus U+FEFF. Rust's `char::is_whitespace`
/// and the `regex` crate's `\s` are White_Space, so the fork's patterns read with this instead.
pub fn is_js_space(c: char) -> bool {
    c != '\u{85}' && (c.is_whitespace() || c == '\u{feff}')
}
