//! `blank_rust_code`: Rust source with its comments and literal contents blanked.

use super::is_ident_char::is_ident_char;

/// The bytes the UTF-8 character starting with `lead` takes.
fn char_len(lead: u8) -> usize {
    match lead {
        0xf0..=0xff => 4,
        0xe0..=0xef => 3,
        0xc0..=0xdf => 2,
        _ => 1,
    }
}

fn find(b: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    (from..=b.len().saturating_sub(needle.len())).find(|&i| b[i..].starts_with(needle))
}

/// The end of the nested `/* … */` comment opening at `i`.
fn block_comment_end(b: &[u8], i: usize) -> usize {
    let mut depth = 1;
    let mut j = i + 2;
    while j < b.len() && depth > 0 {
        if b[j] == b'/' && b.get(j + 1) == Some(&b'*') {
            depth += 1;
            j += 2;
        } else if b[j] == b'*' && b.get(j + 1) == Some(&b'/') {
            depth -= 1;
            j += 2;
        } else {
            j += 1;
        }
    }
    j
}

/// For a `"` at `i` that closes a raw string's prefix (`r"`, `r#"`, after a `b` or `c` too, the `r` no end of a longer
/// name): how many `#`s it has.
fn raw_hashes(b: &[u8], i: usize) -> Option<usize> {
    let mut k = i.checked_sub(1)?;
    while b[k] == b'#' {
        k = k.checked_sub(1)?;
    }
    if b[k] != b'r' {
        return None;
    }
    let mut p = k.checked_sub(1);
    if p.is_some_and(|p| b[p] == b'b' || b[p] == b'c') {
        p = p.and_then(|p| p.checked_sub(1));
    }
    (!is_ident_char(p.map(|p| b[p]))).then_some(i - 1 - k)
}

/// Rust source with its comments, and the contents of its strings, raw strings and character literals, blanked as
/// spaces (the fork's `blankRustCode`): byte offsets and newlines stay, so an offset still maps to its line and column.
/// A lifetime (`'a`) is no character literal. A blanked multi-byte character is as many spaces as it has bytes.
pub fn blank_rust_code(src: &str) -> String {
    let b = src.as_bytes();
    let n = b.len();
    let mut out = b.to_vec();
    let mut blank = |from: usize, to: usize| {
        for c in out.iter_mut().take(to.min(n)).skip(from) {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    let mut i = 0;
    while i < n {
        let (c, d) = (b[i], b.get(i + 1).copied());
        if c == b'/' && d == Some(b'/') {
            let to = find(b, b"\n", i).unwrap_or(n);
            blank(i, to);
            i = to;
        } else if c == b'/' && d == Some(b'*') {
            let to = block_comment_end(b, i);
            blank(i, to);
            i = to;
        } else if c == b'"' {
            if let Some(hashes) = raw_hashes(b, i) {
                let mut closer = vec![b'"'];
                closer.extend(std::iter::repeat_n(b'#', hashes));
                let to = find(b, &closer, i + 1).unwrap_or(n);
                blank(i + 1, to);
                i = n.min(to + closer.len());
                continue;
            }
            let mut j = i + 1;
            while j < n && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            blank(i + 1, j.min(n));
            i = n.min(j + 1);
        } else if c == b'\'' && d == Some(b'\\') {
            match find(b, b"'", i + 3).filter(|&end| end - i <= 12) {
                Some(end) => {
                    blank(i + 1, end);
                    i = end + 1;
                }
                None => i += 1,
            }
        } else if c == b'\'' && d.is_some_and(|d| d != b'\n') {
            let len = d.map_or(1, char_len);
            if b.get(i + 1 + len) == Some(&b'\'') {
                blank(i + 1, i + 1 + len);
                i += 2 + len;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}
