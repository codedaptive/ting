//! Missing-name notes require an internal hump, identifier underscore or qualified member, not sentence case.
pub fn is_identifier_shaped_token(token: &str) -> bool {
    let word = |c: u8| c.is_ascii_alphanumeric();
    token.as_bytes().windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase())
        || token.as_bytes().windows(3).any(|w| word(w[0]) && w[1] == b'_' && word(w[2]))
        || token.contains('.')
        || token.contains("::")
}
