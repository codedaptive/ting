//! `is_js_space`: JavaScript's `\s`, on a `js_view` byte.

/// Whether `b` is a unit JavaScript's `\s` matches: ASCII tab, newline, vertical tab, form feed, carriage return and
/// space, or 0xA0, the byte `js_view` gives the non-ASCII spaces.
pub fn is_js_space(b: u8) -> bool {
    matches!(b, b'\t' | b'\n' | 0x0B | 0x0C | b'\r' | b' ' | 0xA0)
}
