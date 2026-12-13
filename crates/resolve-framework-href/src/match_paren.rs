//! The `)` matching an opening `(` (fork frameworks/expo-router.ts:172-197).

use crate::skip_template::skip_template;

/// Byte index of the `)` matching the `(` at `open`, skipping string and template bodies; `None` when unbalanced.
/// Scans ASCII delimiters only, so every index it returns is a char boundary.
pub(crate) fn match_paren(s: &str, open: usize) -> Option<usize> {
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
            b'`' => i = skip_template(s, i),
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
