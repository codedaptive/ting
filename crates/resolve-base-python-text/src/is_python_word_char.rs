//! The Python reads' word character.

/// Whether `c` is a word character as the fork's Python patterns read one: JavaScript's `\w` without the `u` flag,
/// ASCII letters, digits and `_` (e.g. name-matcher.ts:658, `(?<![\w.])<name>\b`). A non-ASCII letter is no word
/// character there, though Python accepts it in an identifier.
pub fn is_python_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
