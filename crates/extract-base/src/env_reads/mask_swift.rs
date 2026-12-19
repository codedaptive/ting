use super::{literal::Literal, mask_code::mask_code};

pub(crate) fn mask_swift(text: &str) -> String {
    let bytes = text.as_bytes();
    mask_code(text, b'/', true, |i| {
        if bytes[i] != b'"' {
            return None;
        }
        let hashes = &bytes[text[..i].trim_end_matches('#').len()..i];
        let triple = bytes[i..].starts_with(b"\"\"\"");
        let width = if triple { 3 } else { 1 };
        Some(Literal {
            close: [&bytes[i..i + width], hashes].concat().into(),
            width,
            multiline: triple,
            escape: [b"\\", hashes].concat().into(),
            interpolation: Some([b"\\", hashes, b"("].concat().into()),
        })
    })
}
