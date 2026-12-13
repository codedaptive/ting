//! `go_statement_end`: where a Go statement ends.

/// Where the statement declaring at `at` ends: the first newline or `;` outside brackets, a bracket closing one
/// opened before `at`, or the text's end (fork `goStatementEnd`, `src/resolution/name-matcher.ts:3645-3654`).
pub fn go_statement_end(code: &str, at: usize) -> usize {
    let mut depth = 0i64;
    for (i, &c) in code.as_bytes().iter().enumerate().skip(at) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth < 0 {
                    return i;
                }
            }
            b'\n' | b';' if depth == 0 => return i,
            _ => {}
        }
    }
    code.len()
}
