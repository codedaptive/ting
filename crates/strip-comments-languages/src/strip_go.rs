//! `strip_go`: blank comments in Go text.

use super::blank_range::blank_range;
use super::byte_at::byte_at;
use super::into_text::into_text;
use super::skip_block::skip_block;
use super::skip_line::skip_line;
use super::skip_quoted::skip_quoted;

/// `//` and `/* */` comments blanked. A backtick raw string has no escapes and can span lines; `"` strings and `'`
/// rune literals end at a newline.
pub(super) fn strip_go(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let c2 = byte_at(bytes, i + 1);
        if c == b'/' && c2 == b'*' {
            let end = skip_block(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
        } else if c == b'/' && c2 == b'/' {
            let end = skip_line(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
        } else if c == b'`' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'`' {
                i += 1;
            }
            i = (i + 1).min(bytes.len());
        } else if c == b'"' || c == b'\'' {
            i = skip_quoted(bytes, i, c, true);
        } else {
            i += 1;
        }
    }
    into_text(out)
}
