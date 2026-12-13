//! `is_word`: JavaScript's `\w`, on a `js_view` byte.

/// Whether `b` is a unit JavaScript's `\w` matches (no `u` flag): ASCII letters, digits and `_`.
pub fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
