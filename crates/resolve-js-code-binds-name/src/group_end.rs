//! `group_end`: a balanced group a parameter's type or default can hold, two levels deep (4fdda779
//! name-matcher.ts:14023-14026: PARAM_PAREN, PARAM_BRACE, PARAM_BRACKET).
//!
//! A group ends at its first closer, so the pattern has one end from a given start. Offsets are bytes.

/// `\((?:[^()]|\([^()]*\))*\)` and its `{}` and `[]` forms: the end past the group opened at `p`, two levels deep.
/// `None` when it does not close, or nests a third level.
pub(crate) fn group_end(t: &[u8], p: usize, open: u8, close: u8) -> Option<usize> {
    let mut k = p + 1;
    loop {
        match *t.get(k)? {
            b if b == close => return Some(k + 1),
            b if b == open => {
                k += 1;
                loop {
                    match *t.get(k)? {
                        b if b == close => break,
                        b if b == open => return None,
                        _ => k += 1,
                    }
                }
                k += 1;
            }
            _ => k += 1,
        }
    }
}
