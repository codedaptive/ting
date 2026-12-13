//! `is_cpp_word_char`: whether a character continues a C++ identifier.

/// Whether `c` continues a C++ identifier as the fork's regexes read one: an ASCII letter, digit or `_`
/// (JavaScript's `\w`).
pub fn is_cpp_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
