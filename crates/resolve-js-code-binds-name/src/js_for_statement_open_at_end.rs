//! `js_for_statement_open_at_end`: whether a `for` head's declaration is in scope at the end of the code (4fdda779
//! name-matcher.ts:13903-13917).

use crate::js_body_end::js_body_end;

/// Whether the declaration at `at`, in a `for` head, is still in scope at the end of `code`: the head is still open,
/// or it closed with `)` and the statement after it is (`js_body_end`). A bracket that closes first ends its scope.
pub(crate) fn js_for_statement_open_at_end(code: &str, at: usize) -> bool {
    let mut depth = 0usize;
    for (i, &b) in code.as_bytes().iter().enumerate().skip(at) {
        match b {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth == 0 => return b == b')' && js_body_end(code, i + 1) == code.len(),
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
    }
    true
}
