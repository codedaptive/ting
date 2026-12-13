//! `blank_string_contents`: blank what is inside string literals.

use super::is_regex_start_before::is_regex_start_before;

/// The index of the `/` closing a regex literal opened at `i`, when `text[i]` can open one (see
/// `is_regex_start_before`) and the literal closes on its line.
fn regex_literal_end(text: &[u8], i: usize) -> Option<usize> {
    let from = i.saturating_sub(32);
    if !is_regex_start_before(&String::from_utf8_lossy(&text[from..i])) {
        return None;
    }
    let mut end = i + 1;
    let mut in_class = false;
    while end < text.len() && text[end] != b'\n' {
        match text[end] {
            b'\\' => end += 1,
            b'[' => in_class = true,
            b']' => in_class = false,
            b'/' if !in_class => break,
            _ => {}
        }
        end += 1;
    }
    (text.get(end) == Some(&b'/')).then_some(end)
}

/// `text` with the contents of every `"`, `'` and `` ` `` string replaced by spaces, quotes and offsets kept. Template
/// interpolations are blanked too: a caller checking executable expressions must read them in the original source.
/// A `/` that opens a regex literal is left as it is, and its offset and its closing `/`'s are pushed to
/// `regex_literals` when given. As in the fork, a backslash blanks the byte after it, a newline included.
pub fn blank_string_contents(text: &str, regex_literals: Option<&mut Vec<usize>>) -> String {
    let bytes = text.as_bytes();
    let mut out = bytes.to_vec();
    let mut literals = regex_literals;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'/' {
            if let Some(end) = regex_literal_end(bytes, i) {
                if let Some(found) = literals.as_deref_mut() {
                    found.push(i);
                    found.push(end);
                }
                i = end + 1;
                continue;
            }
        }
        if c == b'"' || c == b'\'' || c == b'`' {
            i += 1;
            while i < bytes.len() && bytes[i] != c {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    out[i] = b' ';
                    out[i + 1] = b' ';
                    i += 2;
                    continue;
                }
                if c != b'`' && bytes[i] == b'\n' {
                    break;
                }
                if bytes[i] != b'\n' {
                    out[i] = b' ';
                }
                i += 1;
            }
            if bytes.get(i) == Some(&c) {
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}
