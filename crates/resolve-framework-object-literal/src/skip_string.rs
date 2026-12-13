//! `skip_string`: the quote closing a string or template (4fdda779 frameworks/object-literal.ts:39-56).

use crate::match_bracket::match_bracket;

/// The offset of the quote closing the string or template opened at `at`, a template's `${…}` stepped over; `None`
/// when it does not close.
pub fn skip_string(s: &str, at: usize) -> Option<usize> {
    let b = s.as_bytes();
    let quote = b[at];
    let mut i = at + 1;
    while i < b.len() {
        let ch = b[i];
        if ch == b'\\' {
            i += 2;
            continue;
        }
        if ch == quote {
            return Some(i);
        }
        if quote == b'`' && ch == b'$' && b.get(i + 1) == Some(&b'{') {
            i = match_bracket(s, i + 1)?;
        }
        i += 1;
    }
    None
}
