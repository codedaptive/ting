//! `is_opener`: does this byte open a bracket group?

/// `[` and `(` always; `<` too in an angle-bracket list.
pub(super) fn is_opener(c: u8, angle: bool) -> bool {
    c == b'[' || c == b'(' || (angle && c == b'<')
}
