//! Word classification for language hooks.

/// Whether `text` is one or more of JavaScript's `\w` (an ASCII letter, digit or `_`).
pub fn is_js_word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(shared_text::is_word_byte)
}
