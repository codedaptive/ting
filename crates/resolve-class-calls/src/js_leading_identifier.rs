//! `js_leading_identifier`: the JavaScript identifier a text starts with.

use ::resolve_base::source_text::is_js_word_char;

/// The leading `[A-Za-z_$][A-Za-z0-9_$]*` of `text` (the fork's identifier head, name-matcher.ts:21301 and :30953,
/// its `\w` ASCII-only), or `None` when `text` does not start with one: `Logger<T>` gives `Logger`, `pino.Logger`
/// gives `pino`.
pub(crate) fn js_leading_identifier(text: &str) -> Option<&str> {
    let end = text
        .find(|c: char| !is_js_word_char(c))
        .unwrap_or(text.len());
    let head = &text[..end];
    (!head.is_empty() && !head.starts_with(|c: char| c.is_ascii_digit())).then_some(head)
}
