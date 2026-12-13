//! Whether Python text spells a name as a word of its own.

use resolve_base_python_text::is_python_word_char;

/// Whether `text` spells `name` as a word of its own, the fork's `(?<![\w.])<name>\b(?!\s*[.\[])`
/// (name-matcher.ts:658): not after a word character or `.` (an attribute), ending at a word boundary, and not
/// followed, after any whitespace, by `.` or `[` (the name read, not bound). `\w` and `\b` are ASCII, as in
/// JavaScript (`is_python_word_char`). Rust's regex has no look-behind or look-ahead, so each place `name` starts is
/// checked by hand.
pub fn names_python_word(text: &str, name: &str) -> bool {
    text.char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .any(|at| {
            if !text[at..].starts_with(name) {
                return false;
            }
            let before = text[..at].chars().next_back();
            let rest = &text[at + name.len()..];
            let last = name.chars().next_back().or(before);
            !before.is_some_and(|c| is_python_word_char(c) || c == '.')
                && last.is_some_and(is_python_word_char) != rest.chars().next().is_some_and(is_python_word_char)
                && !matches!(rest.trim_start().chars().next(), Some('.' | '['))
        })
}
