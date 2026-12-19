use super::literal::Literal;

pub(crate) fn mask_code<'a>(
    text: &'a str,
    line: u8,
    nested: bool,
    literal: impl Fn(usize) -> Option<Literal<'a>>,
) -> String {
    let bytes = text.as_bytes();
    let mut out = bytes.to_vec();
    let mut stack = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(end) = comment_end(bytes, i, line, nested) {
            blank(&mut out[i..end]);
            i = end;
        } else if let Some(string) = literal(i) {
            i += string.width;
            i = body(bytes, &mut out, i, string, &mut stack);
        } else if let Some((_, open, close, depth)) = stack.last_mut() {
            let token = bytes[i];
            i += 1;
            if token == *open {
                *depth += 1;
            } else if token == *close {
                *depth -= 1;
                if *depth != 0 {
                    continue;
                }
                if let Some((string, ..)) = stack.pop() {
                    i = body(bytes, &mut out, i, string, &mut stack);
                }
            }
        } else {
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

fn blank(span: &mut [u8]) {
    for byte in span {
        if !matches!(*byte, b'\r' | b'\n') {
            *byte = b' ';
        }
    }
}

fn comment_end(bytes: &[u8], i: usize, line: u8, nested: bool) -> Option<usize> {
    let rest = &bytes[i..];
    if bytes[i] != line {
        return None;
    }
    if line == b'#' || rest.starts_with(b"//") {
        return Some(i + rest.iter().position(|b| *b == b'\n').unwrap_or(rest.len()));
    }
    if !rest.starts_with(b"/*") {
        return None;
    }
    let mut depth = 1;
    let mut end = i + 2;
    while end < bytes.len() && depth > 0 {
        if bytes[end..].starts_with(b"*/") {
            depth -= 1;
            end += 2;
        } else if nested && bytes[end..].starts_with(b"/*") {
            depth += 1;
            end += 2;
        } else {
            end += 1;
        }
    }
    Some(end)
}

fn body<'a>(
    bytes: &[u8],
    out: &mut [u8],
    start: usize,
    string: Literal<'a>,
    stack: &mut Vec<(Literal<'a>, u8, u8, usize)>,
) -> usize {
    if string.close.as_ref() == b"/" {
        return regex_body(bytes, out, start);
    }
    let mut i = start;
    while i < bytes.len() {
        let rest = &bytes[i..];
        if rest.starts_with(&string.close) {
            blank(&mut out[start..i]);
            return i + string.close.len();
        }
        if !string.multiline && bytes[i] == b'\n' {
            break;
        }
        if string.interpolation.as_deref() == Some(b"{") && rest.starts_with(b"{{") {
            i += 2;
            continue;
        }
        if let Some(marker) = string.interpolation.as_deref().filter(|m| rest.starts_with(m)) {
            blank(&mut out[start..i]);
            let (open, close) = if marker.ends_with(b"(") {
                (b'(', b')')
            } else {
                (b'{', b'}')
            };
            i += marker.len();
            stack.push((string, open, close, 1));
            return i;
        }
        if !string.escape.is_empty() && rest.starts_with(&string.escape) {
            i += string.escape.len();
        }
        i += 1;
    }
    blank(&mut out[start..i.min(bytes.len())]);
    i
}

fn regex_body(bytes: &[u8], out: &mut [u8], start: usize) -> usize {
    let mut class = false;
    let mut escaped = false;
    for (i, &byte) in bytes.iter().enumerate().skip(start) {
        match byte {
            b'\r' | b'\n' => break,
            _ if escaped => escaped = false,
            b'\\' => escaped = true,
            b'[' => class = true,
            b']' => class = false,
            b'/' if !class => {
                blank(&mut out[start..i]);
                return i + 1;
            }
            _ => (),
        }
    }
    start
}
