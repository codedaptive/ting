//! `close_paren`: the `)` that balances a `(` (fork 4fdda779, tier-synthesizer.ts:69-94).

use crate::template_end::template_end;

/// Byte index of the `)` that closes the `(` at `open`, skipping quoted strings and template literals; `None` when
/// unbalanced (4fdda779 :69-94; the fork's doc says "just past", its code returns the `)` itself).
pub(crate) fn close_paren(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'`' => i = template_end(s, i),
            b'(' => depth += 1,
            b')' => {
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
