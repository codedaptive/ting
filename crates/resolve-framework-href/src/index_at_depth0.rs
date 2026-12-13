//! The first top-level occurrence of a delimiter (fork frameworks/expo-router.ts:302-326).

use crate::skip_template::skip_template;

/// Byte index of the first ASCII `ch` at bracket depth 0 and outside strings, from `from`; `None` when absent.
/// `?.` and `??` are not a ternary's `?`.
pub(crate) fn index_at_depth0(s: &str, ch: u8, from: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut i = from;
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
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'?' if matches!(b.get(i + 1), Some(b'.' | b'?')) => i += 1,
            c if depth == 0 && c == ch => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}
