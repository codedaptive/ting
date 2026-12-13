//! `rust_code_braces`: the braces of Rust text that are code.

/// The length of the char literal at `at` (`'{'`, `'\''`, `'\u{7f}'`), if one starts there; any other quote starts a
/// lifetime or a label.
fn char_literal(b: &[u8], at: usize) -> Option<usize> {
    let body = at + 1;
    let end = match *b.get(body)? {
        b'\\' => match *b.get(body + 1)? {
            b'u' if b.get(body + 2) == Some(&b'{') => {
                let close = (body + 3..b.len().min(body + 10)).find(|&i| b[i] == b'}')?;
                let digits = &b[body + 3..close];
                (!digits.is_empty() && digits.len() <= 6 && digits.iter().all(u8::is_ascii_hexdigit)).then_some(close + 1)?
            }
            b'x' => {
                let hex = b.get(body + 2..body + 4)?;
                hex.iter().all(u8::is_ascii_hexdigit).then_some(body + 4)?
            }
            _ => body + 2,
        },
        b'\'' | b'\n' => return None,
        c => body + if c < 0x80 { 1 } else if c >= 0xf0 { 4 } else if c >= 0xe0 { 3 } else { 2 },
    };
    (b.get(end) == Some(&b'\'')).then_some(end + 1 - at)
}

/// The offset past the string whose opening quote is at `at`: the next quote no odd run of backslashes escapes.
fn string_end(b: &[u8], at: usize) -> usize {
    let mut end = at;
    loop {
        let Some(next) = (end + 1..b.len()).find(|&i| b[i] == b'"') else {
            return b.len();
        };
        end = next;
        let slashes = (0..end).rev().take_while(|&i| b[i] == b'\\').count();
        if slashes % 2 == 0 {
            return end + 1;
        }
    }
}

/// For `r"`, `r#"`, `br##"` … at `at` (`r` a word on its own): the offset past the raw string it opens.
fn raw_string_end(b: &[u8], at: usize) -> Option<usize> {
    let word_before = at > 0 && (b[at - 1].is_ascii_alphanumeric() || b[at - 1] == b'_');
    let r = if b.get(at) == Some(&b'b') { at + 1 } else { at };
    if word_before || b.get(r) != Some(&b'r') {
        return None;
    }
    let hashes = b[r + 1..].iter().take_while(|&&c| c == b'#').count();
    if b.get(r + 1 + hashes) != Some(&b'"') {
        return None;
    }
    let mut closer = vec![b'"'];
    closer.extend(std::iter::repeat_n(b'#', hashes));
    let from = r + 2 + hashes;
    let close = (from..=b.len().saturating_sub(closer.len())).find(|&i| b[i..].starts_with(&closer));
    Some(close.map_or(b.len(), |c| c + closer.len()))
}

/// The offsets of the braces of `text` (comments already blanked) that are code: none in a string, raw string or
/// char literal (the fork's `rustCodeBraces`).
pub fn rust_code_braces(text: &str) -> Vec<usize> {
    let b = text.as_bytes();
    let mut braces = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'{' | b'}' => {
                braces.push(i);
                i += 1;
            }
            b'\'' => i += char_literal(b, i).unwrap_or(1),
            b'"' => i = string_end(b, i),
            b'b' | b'r' => i = raw_string_end(b, i).unwrap_or(i + 1),
            _ => i += 1,
        }
    }
    braces
}
