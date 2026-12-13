//! `is_ident_char`: can a byte be part of a Rust identifier?

/// An ASCII letter, digit or `_`, or a byte of a non-ASCII character (the fork's `isIdentChar`, which counts every
/// character above U+007F). `None` (before the start, past the end) is no identifier character.
pub fn is_ident_char(c: Option<u8>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_' || c > 127)
}
