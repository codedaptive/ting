//! `strip_c_style`: blank comments in JS, TS, Java, C#, Swift, C and C++ text.

use super::blank_range::blank_range;
use super::byte_at::byte_at;
use super::into_text::into_text;
use super::skip_block::skip_block;
use super::skip_line::skip_line;
use super::skip_quoted::skip_quoted;

/// `//` and `/* */` comments blanked (not nested). Strings are skipped so a marker inside one stays: `"` and `` ` ``
/// always, `'` when `single_quote_strings` (JS and TS; in C a `'` is a character literal). Only a template literal
/// spans lines.
pub(super) fn strip_c_style(src: &str, single_quote_strings: bool) -> String {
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
        } else if c == b'"' || c == b'`' || (single_quote_strings && c == b'\'') {
            i = skip_quoted(bytes, i, c, c != b'`');
        } else {
            i += 1;
        }
    }
    into_text(out)
}
