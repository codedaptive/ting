//! `js_block_end`: where the block that holds an offset closes (4fdda779 name-matcher.ts:13842-13853).

/// Where the block holding `at` (just inside a body's `{`, or where a declaration starts) closes: the byte offset of
/// its `}`, or `code.len()` when it is still open at the end of `code` (the fork's `jsBlockOpenAtEnd` asks for that).
pub(crate) fn js_block_end(code: &str, at: usize) -> usize {
    let mut depth = 0usize;
    for (i, &b) in code.as_bytes().iter().enumerate().skip(at) {
        match b {
            b'{' => depth += 1,
            b'}' if depth == 0 => return i,
            b'}' => depth -= 1,
            _ => {}
        }
    }
    code.len()
}
