//! Co-naming may corroborate prose; code-shaped tokens identify symbols without that extra evidence.
pub fn is_precise_token(token: &str) -> bool {
    token.contains(['.', '_', '$', '/'])
        || token.contains("::")
        || token.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        || token.as_bytes().windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase())
}
