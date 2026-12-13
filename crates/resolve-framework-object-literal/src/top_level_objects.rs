//! `top_level_objects`: each `{…}` written directly in a span (4fdda779 frameworks/object-literal.ts:58-75).

use crate::match_bracket::match_bracket;
use crate::skip_string::skip_string;
use std::ops::Range;

/// Each object opened in `[from, to)`, as the byte offsets of its `{` and its closing `}`, in source order. Strings
/// and templates are stepped over, an object's own contents are not searched, and any other bracket is looked
/// through, so an object inside `[…]` or `(…)` counts. An unclosed string or object ends the scan.
pub fn top_level_objects(s: &str, from: usize, to: usize) -> Vec<Range<usize>> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = from;
    while i < to.min(b.len()) {
        match b[i] {
            b'"' | b'\'' | b'`' => match skip_string(s, i) {
                Some(end) => i = end,
                None => return out,
            },
            b'{' => match match_bracket(s, i) {
                Some(end) => {
                    out.push(i..end);
                    i = end;
                }
                None => return out,
            },
            _ => {}
        }
        i += 1;
    }
    out
}
