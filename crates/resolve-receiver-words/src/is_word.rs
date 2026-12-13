//! `is_word`: a word as JavaScript's ASCII `\w+` reads it.

/// Whether `s` is one or more ASCII letters, digits or `_` (JavaScript's `^\w+$`).
pub fn is_word(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
