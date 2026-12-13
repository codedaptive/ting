//! `dart_group_open`: the `(` of the parenthesized group around an offset.

/// How far back the `(` is looked for, in bytes (the fork's 4000 UTF-16 units: the same on ASCII). It bounds the
/// walk to the expression around the offset.
const REACH: usize = 4000;

/// The byte offset of the `(` of the parenthesized group around `at`, read backwards (fork `dartGroupOpen`,
/// `name-matcher.ts:6039-6054`): nested `(…)` and `{…}` groups are passed over; a `;` or an unmatched `{` first, or
/// no `(` within `REACH`, is `None`.
pub fn dart_group_open(text: &str, at: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let (mut parens, mut braces) = (0usize, 0usize);
    for k in (0..at).rev().take_while(|k| at - k < REACH) {
        let Some(&ch) = bytes.get(k) else {
            continue;
        };
        match ch {
            b'}' => braces += 1,
            b'{' if braces == 0 => return None,
            b'{' => braces -= 1,
            _ if braces > 0 => {}
            b')' => parens += 1,
            b'(' if parens == 0 => return Some(k),
            b'(' => parens -= 1,
            b';' => return None,
            _ => {}
        }
    }
    None
}
