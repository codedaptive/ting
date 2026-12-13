//! `go_header_value_end`: where an `if` / `for` / `switch` header's simple statement ends.

/// Where the header statement whose value starts at `at` ends: its `;`, the `{` its block opens with, or its line's
/// end, outside `(…)` and `[…]`; a bracket closing one opened before `at`; or the text's end (fork
/// `goHeaderValueEnd`, `src/resolution/name-matcher.ts:27827-27837`).
pub fn go_header_value_end(code: &str, at: usize) -> usize {
    let mut depth = 0i64;
    for (i, &c) in code.as_bytes().iter().enumerate().skip(at) {
        match c {
            b'(' | b'[' => depth += 1,
            b')' | b']' => {
                depth -= 1;
                if depth < 0 {
                    return i;
                }
            }
            b';' | b'{' | b'\n' if depth == 0 => return i,
            _ => {}
        }
    }
    code.len()
}
