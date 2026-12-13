//! `strip_erlang`: blank comments in Erlang text.

use super::blank_range::blank_range;
use super::into_text::into_text;
use super::skip_line::skip_line;
use super::skip_quoted::skip_quoted;

/// `%` starts a line comment unless it sits inside a `"string"`, a `'quoted atom'`, or is the character literal `$%`.
/// Strings and quoted atoms are left intact (a behaviour callback name can be a quoted atom).
pub(super) fn strip_erlang(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'"' || c == b'\'' {
            i = skip_quoted(bytes, i, c, false);
        } else if c == b'$' {
            // A character literal: the next character, or an escape, is data.
            i += 1;
            if i < bytes.len() && bytes[i] == b'\\' {
                i += 1;
            }
            i += 1;
        } else if c == b'%' {
            let end = skip_line(bytes, i);
            blank_range(&mut out, i, end);
            i = end;
        } else {
            i += 1;
        }
    }
    into_text(out)
}
