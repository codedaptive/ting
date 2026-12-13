//! `is_raw_string_prefix`: the fork's `RAW_STRING_PREFIX`, `/^(?:u8|[uUL])?R$/`.

/// Whether `word` (the identifier that ends right at a `"`) makes the string a raw string: `R`, `u8R`, `uR`, `UR`
/// or `LR`.
pub fn is_raw_string_prefix(word: &[u8]) -> bool {
    matches!(word, b"R" | b"u8R" | b"uR" | b"UR" | b"LR")
}
