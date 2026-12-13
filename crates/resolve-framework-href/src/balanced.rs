//! Whether an initializer is complete (fork frameworks/expo-router.ts:224-233,515-530).

use crate::skip_template::skip_template;

/// True when every string and template opened in `s` closes and no bracket is left open.
pub(crate) fn balanced(s: &str) -> bool {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => {
                let end = string_end(s, i);
                if end >= b.len() {
                    return false;
                }
                i = end;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    depth <= 0
}

/// Byte index of the quote closing the literal that opens at `at`, or `s.len()` (expo-router.ts:225-233).
fn string_end(s: &str, at: usize) -> usize {
    let b = s.as_bytes();
    if b[at] == b'`' {
        return skip_template(s, at);
    }
    let mut i = at + 1;
    while i < b.len() {
        if b[i] == b'\\' {
            i += 1;
        } else if b[i] == b[at] {
            return i;
        }
        i += 1;
    }
    b.len()
}
