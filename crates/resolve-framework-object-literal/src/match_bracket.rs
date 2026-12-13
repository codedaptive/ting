//! `match_bracket`: the bracket closing the one opened at an offset (4fdda779 frameworks/object-literal.ts:20-37).
//!
//! Offsets here and in `skip_string` are bytes; every delimiter is ASCII, so the offset of one is a char
//! boundary, and the answers are the fork's, which counts UTF-16 units.

use crate::skip_string::skip_string;

/// The offset of the bracket closing the one at `open`, any kind closing any kind as in the fork, strings and
/// templates stepped over; `None` when it does not close.
pub fn match_bracket(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth: i64 = 0;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => i = skip_string(s, i)?,
            b'[' | b'{' | b'(' => depth += 1,
            b']' | b'}' | b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}
