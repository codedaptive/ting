//! `rust_before_where`: cut an impl's where keyword without cutting an identifier that contains it.

pub(crate) fn rust_before_where(text: &str) -> &str {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let at = text.match_indices("where").map(|(i, _)| i).find(|i| {
        text.as_bytes()
            .get(i.wrapping_sub(1))
            .is_none_or(|c| !word(*c))
            && text.as_bytes().get(i + 5).is_none_or(|c| !word(*c))
    });
    at.map_or(text, |i| &text[..i])
}
