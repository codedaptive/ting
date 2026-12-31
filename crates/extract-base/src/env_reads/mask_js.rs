use strip_comments::strip_comments::is_regex_start_before;

use super::{literal::Literal, mask_code::mask_code};

pub(crate) fn mask_js(text: &str) -> String {
    let bytes = text.as_bytes();
    mask_code(text, b'/', false, |i| {
        let template = bytes[i] == b'`';
        match bytes[i] {
            b'\'' | b'"' | b'`' => (),
            b'/' if is_regex_start_before(&text[window_start(text, i)..i]) => (),
            _ => return None,
        }
        Some(Literal {
            close: bytes[i..=i].into(),
            width: 1,
            multiline: template,
            escape: b"\\"[..].into(),
            interpolation: template.then_some(b"${"[..].into()),
        })
    })
}

fn window_start(text: &str, i: usize) -> usize {
    let mut from = i.saturating_sub(32);
    while !text.is_char_boundary(from) {
        from -= 1;
    }
    from
}
