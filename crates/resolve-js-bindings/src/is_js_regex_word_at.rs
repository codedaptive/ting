//! `is_js_regex_word_at`: the JavaScript regex `\w` at a byte offset, for its `\b`.

/// Whether the byte at `at` is a JavaScript regex `\w` (ASCII letters, digits and `_`; not `$`), which is what the
/// fork's `\b` (`name-matcher.ts:13994`, `14046`) reads on either side of a boundary. False past the end.
pub(crate) fn is_js_regex_word_at(b: &[u8], at: usize) -> bool {
    b.get(at).is_some_and(|&c| c.is_ascii_alphanumeric() || c == b'_')
}
