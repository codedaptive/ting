//! `strip_ruby`: blank comments in Ruby text.

use super::blank_range::blank_range;
use super::into_text::into_text;
use super::skip_line::skip_line;
use super::skip_quoted::skip_quoted;

/// The index after a `=begin` block opening at `i`: past the line of the `=end` that closes it (after optional
/// indentation), or the end of the text.
fn skip_begin_block(bytes: &[u8], start: usize) -> usize {
    let mut i = start + "=begin".len();
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            if bytes[j..].starts_with(b"=end") {
                return skip_line(bytes, j + "=end".len());
            }
        }
        i += 1;
    }
    i
}

/// `#` comments and `=begin`/`=end` blocks (the `=begin` at a line's start) blanked; `'` and `"` strings skipped.
pub(super) fn strip_ruby(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    let mut at_line_start = true;
    while i < bytes.len() {
        let c = bytes[i];
        if at_line_start && c == b'=' && bytes[i..].starts_with(b"=begin") {
            let end = skip_begin_block(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
            at_line_start = i > 0 && bytes[i - 1] == b'\n';
        } else if c == b'"' || c == b'\'' {
            i = skip_quoted(bytes, i, c, true);
            at_line_start = false;
        } else if c == b'#' {
            let end = skip_line(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
            at_line_start = false;
        } else {
            if c == b'\n' {
                at_line_start = true;
            } else if c != b' ' && c != b'\t' {
                at_line_start = false;
            }
            i += 1;
        }
    }
    into_text(out)
}
