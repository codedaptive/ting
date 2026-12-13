//! `is_go_ident`: whether a name is one Go identifier.


/// Whether `name` is an ASCII letter or `_` followed by ASCII word characters (fork `/^[A-Za-z_]\w*$/`,
/// `src/resolution/name-matcher.ts:3099`, whose `\w` is ASCII).
pub fn is_go_ident(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(is_go_ident_byte)
}

/// `[0-9A-Za-z_]`, the fork's `isGoIdentChar` (`src/resolution/name-matcher.ts:3421-3423`) and JavaScript's `\w`.
pub fn is_go_ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}
