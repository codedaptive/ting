//! The ASCII identifier shape the pinned call port tests with `/^[A-Za-z_]\w*$/`, shared by the JS-ported call
//! names and the Rust receiver chains (kernel is_rust_ident is the same shape).

/// Whether `text` is one ASCII word name: a letter or `_`, then letters, digits or `_`. JavaScript's `\w` is
/// ASCII-only, so a non-ASCII letter does not match.
pub fn is_word_name(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
