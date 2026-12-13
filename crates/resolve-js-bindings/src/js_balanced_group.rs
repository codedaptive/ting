//! `js_balanced_group`: a bracketed group, two levels deep, in a JS/TS parameter list.

/// The end past the `close` of the group opening with `open` at `i`, holding at most one level of nested groups (fork
/// `PARAM_PAREN`, `PARAM_BRACE`, `PARAM_BRACKET`, `name-matcher.ts:14024-14026`); `None` when `i` holds no `open`
/// or the group does not close within two levels.
pub(crate) fn js_balanced_group(b: &[u8], i: usize, open: u8, close: u8) -> Option<usize> {
    if b.get(i) != Some(&open) {
        return None;
    }
    let mut j = i + 1;
    loop {
        match *b.get(j)? {
            c if c == close => return Some(j + 1),
            c if c == open => {
                j += 1 + b[j + 1..].iter().position(|&c| c == open || c == close)?;
                if b[j] != close {
                    return None;
                }
                j += 1;
            }
            _ => j += 1,
        }
    }
}
