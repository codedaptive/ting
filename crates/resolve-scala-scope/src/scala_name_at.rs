//! `scala_name_at`: where a Scala site's line writes the referenced name.

use ::resolve_base::source_text::is_js_word_char;

/// JavaScript's `\w`: ASCII letters, digits and `_`.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The byte offset of the first `name` in `line` that the fork's `(?<![\w$])name\b` finds (`name-matcher.ts:7681`):
/// not preceded by a word character or `$`, and ending at a word boundary. The `regex` crate has no lookbehind, so
/// both sides are checked by hand at each place the name is written.
pub(crate) fn scala_name_at(line: &str, name: &str) -> Option<usize> {
    let last_is_word = name.chars().next_back().is_some_and(is_word);
    line.match_indices(name).map(|(at, _)| at).find(|&at| {
        !line[..at].chars().next_back().is_some_and(is_js_word_char)
            && line[at + name.len()..].chars().next().is_some_and(is_word) != last_is_word
    })
}
