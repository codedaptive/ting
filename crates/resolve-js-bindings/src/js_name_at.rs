//! `js_name_at`: `name` at a byte offset of JS/TS source, not followed by a word character.

use ::resolve_base::source_text::is_js_word_char;

/// Whether `name` sits at `at` in `b` and no `[\w$]` follows it: the fork's `name(?![\w$])` (`name-matcher.ts:14046`,
/// `14049`, `14065`).
pub(crate) fn js_name_at(b: &[u8], at: usize, name: &str) -> bool {
    b[at..].starts_with(name.as_bytes()) && !b.get(at + name.len()).is_some_and(|&c| is_js_word_char(char::from(c)))
}
