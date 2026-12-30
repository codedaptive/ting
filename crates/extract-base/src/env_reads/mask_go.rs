use super::{literal::Literal, mask_code::mask_code};

pub(crate) fn mask_go(text: &str) -> String {
    let bytes = text.as_bytes();
    mask_code(text, b'/', false, |i| {
        let raw = bytes[i] == b'`';
        matches!(bytes[i], b'\'' | b'"' | b'`').then(|| Literal {
            close: bytes[i..=i].into(),
            width: 1,
            multiline: raw,
            escape: if raw { b""[..].into() } else { b"\\"[..].into() },
            interpolation: None,
        })
    })
}
