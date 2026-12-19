use super::{literal::Literal, mask_code::mask_code};

pub(crate) fn mask_python(text: &str) -> String {
    let bytes = text.as_bytes();
    mask_code(text, b'#', false, |i| {
        if !matches!(bytes[i], b'\'' | b'"') {
            return None;
        }
        let triple = bytes[i..].starts_with(&[bytes[i]; 3]);
        let width = if triple { 3 } else { 1 };
        let prefix = text[..i]
            .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
            .next()?;
        let formatted = matches!(prefix.to_ascii_lowercase().as_str(), "f" | "fr" | "rf");
        Some(Literal {
            close: bytes[i..i + width].into(),
            width,
            multiline: triple,
            escape: b"\\"[..].into(),
            interpolation: formatted.then_some(b"{"[..].into()),
        })
    })
}
