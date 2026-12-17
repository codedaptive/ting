//! `is_ascii_identifier`: whether a name is one ASCII identifier without dollar signs.

/// Whether `name` is an ASCII letter or `_` followed by ASCII word characters (fork `/^[A-Za-z_]\w*$/`,
/// `src/resolution/name-matcher.ts:3099`, whose `\w` is ASCII).
pub fn is_ascii_identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(is_word_byte)
}

/// `[0-9A-Za-z_]`, the fork's `isGoIdentChar` (`src/resolution/name-matcher.ts:3421-3423`) and JavaScript's `\w`.
pub fn is_word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}
