//! `vb_close_paren`: the `)` closing a `(`.

/// The byte index of the `)` closing the `(` at byte `open`, counting nesting from `open` on; `None` when it does
/// not close (fork `closeParen`, vbnet-receivers.ts:114-122, whose -1 is `None`).
pub fn vb_close_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, b) in text.bytes().enumerate().skip(open) {
        if b == b'(' {
            depth += 1;
        } else if b == b')' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}
