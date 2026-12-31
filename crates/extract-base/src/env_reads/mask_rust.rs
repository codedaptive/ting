use std::sync::LazyLock;

use regex::Regex;

use super::{literal::Literal, mask_code::mask_code};

pub(crate) fn mask_rust(text: &str) -> String {
    static CHAR: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(r"^'(?:[^'\\\n]|\\(?:u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|.))'").ok()
    });
    let bytes = text.as_bytes();
    mask_code(text, b'/', true, |i| {
        match bytes[i] {
            b'\'' if CHAR.as_ref()?.is_match(&text[i..]) => (),
            b'"' => (),
            _ => return None,
        }
        let prefix = text[..i].trim_end_matches('#');
        let raw = bytes[i] == b'"' && prefix.ends_with('r');
        let hashes = if raw { i - prefix.len() } else { 0 };
        Some(Literal {
            close: if hashes == 0 {
                bytes[i..=i].into()
            } else {
                [vec![b'"'], vec![b'#'; hashes]].concat().into()
            },
            width: 1,
            multiline: true,
            escape: if raw { b""[..].into() } else { b"\\"[..].into() },
            interpolation: None,
        })
    })
}
