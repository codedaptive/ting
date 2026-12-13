//! `is_js_word_char`: the fork's `[\w$]`.

/// The fork's `[\w$]`: JavaScript's `\w` is ASCII-only unless a pattern has both the `i` and `u` flags.
pub fn is_js_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}
