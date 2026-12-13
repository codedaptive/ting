//! `top_level_index`: the first place outside brackets where a test holds (4fdda779, override-parameters.ts:353-374).

use crate::closing_quote::closing_quote;

/// Whether a `<` written right after this byte opens type arguments: a name's last byte (`List<`), or `?`, `]` or
/// `>` (the fork's class `[\w$?\]>]`).
fn opens_arguments_after(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'?' | b']' | b'>')
}

/// The first index in `text` outside brackets, type arguments and string literals where `at(i)` holds. A `<` opens
/// type arguments when written right after a name and not as `<<` or `<=`; the `>` of `->` and `=>` closes none.
pub(crate) fn top_level_index(text: &[u8], at: impl Fn(usize) -> bool) -> Option<usize> {
    let mut depth = 0usize;
    let mut angles = 0usize;
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c == b'"' || c == b'\'' {
            i = closing_quote(text, i) + 1;
            continue;
        }
        if depth == 0 && angles == 0 && at(i) {
            return Some(i);
        }
        let before = i.checked_sub(1).map(|b| text[b]);
        let after = text.get(i + 1).copied();
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'<' if before.is_some_and(opens_arguments_after)
                && !matches!(after, Some(b'<' | b'=')) =>
            {
                angles += 1;
            }
            b'>' if angles > 0 && !matches!(before, Some(b'-' | b'=')) => angles -= 1,
            _ => {}
        }
        i += 1;
    }
    None
}
