//! `strip_python`: blank comments and docstrings in Python text.

use super::blank_range::blank_range;
use super::byte_at::byte_at;
use super::into_text::into_text;
use super::skip_line::skip_line;
use super::skip_quoted::skip_quoted;

/// The index after a triple-quoted string opening at `i`; backslashes skip a byte.
fn skip_triple(bytes: &[u8], mut i: usize, quote: u8) -> usize {
    i += 3;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
        } else if bytes[i] == quote
            && byte_at(bytes, i + 1) == quote
            && byte_at(bytes, i + 2) == quote
        {
            return i + 3;
        } else {
            i += 1;
        }
    }
    i
}

/// `#` comments and triple-quoted strings (docstrings) blanked; a single-line string stays whole, so a `#` in it is
/// not a comment.
pub(super) fn strip_python(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if (c == b'"' || c == b'\'') && byte_at(bytes, i + 1) == c && byte_at(bytes, i + 2) == c {
            let end = skip_triple(bytes, i, c);
            blank_range(&mut out, i, end);
            i = end;
        } else if c == b'"' || c == b'\'' {
            i = skip_quoted(bytes, i, c, true);
        } else if c == b'#' {
            let end = skip_line(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
        } else {
            i += 1;
        }
    }
    into_text(out)
}
