//! `strip_rust`: blank comments in Rust text.

use super::blank_range::blank_range;
use super::byte_at::byte_at;
use super::into_text::into_text;
use super::skip_line::skip_line;
use super::skip_quoted::skip_quoted;

/// The index after a nested block comment opening at `i`.
fn skip_nested_block(bytes: &[u8], mut i: usize) -> usize {
    i += 2;
    let mut depth = 1;
    while i < bytes.len() && depth > 0 {
        if bytes[i] == b'/' && byte_at(bytes, i + 1) == b'*' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'*' && byte_at(bytes, i + 1) == b'/' {
            depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    i
}

/// `//` comments and nested `/* */` comments blanked; `"` strings (which can span lines) and `'` character literals
/// skipped. As in the fork, a lifetime's `'` opens a "character literal" that runs to the next `'` or the line's end.
pub(super) fn strip_rust(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let c2 = byte_at(bytes, i + 1);
        if c == b'/' && c2 == b'*' {
            let end = skip_nested_block(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
        } else if c == b'/' && c2 == b'/' {
            let end = skip_line(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
        } else if c == b'"' {
            i = skip_quoted(bytes, i, c, false);
        } else if c == b'\'' {
            i = skip_quoted(bytes, i, c, true);
        } else {
            i += 1;
        }
    }
    into_text(out)
}
