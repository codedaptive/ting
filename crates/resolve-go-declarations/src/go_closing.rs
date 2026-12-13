//! `go_closing`: where a Go bracket closes.

/// The offset of the bracket closing the one at `at`, counting `(`, `[` and `{` alike, or the end of `code` (fork
/// `goClosing`, `src/resolution/name-matcher.ts:3530-3538`).
pub(crate) fn go_closing(code: &str, at: usize) -> usize {
    let mut depth = 0i64;
    for (i, &c) in code.as_bytes().iter().enumerate().skip(at) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    code.len()
}
