//! `match_brace`: the fork's `RazorExtractor.matchBrace`.

/// The offset of the `}` that closes the `{` at `open` in `src` (a `js_view`), counting braces outside `"…"` and
/// `'…'` literals (a `\` escapes the next unit), `//` line comments and `/* … */` comments; None when it never
/// closes. An unterminated literal or comment runs to the end.
pub(crate) fn match_brace(src: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0i64;
    let mut i = open;
    while i < src.len() {
        let ch = src[i];
        if ch == b'"' || ch == b'\'' {
            i += 1;
            while i < src.len() && src[i] != ch {
                if src[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
        } else if ch == b'/' && src.get(i + 1) == Some(&b'/') {
            while i < src.len() && src[i] != b'\n' {
                i += 1;
            }
        } else if ch == b'/' && src.get(i + 1) == Some(&b'*') {
            i += 2;
            while i < src.len() && !(src[i] == b'*' && src.get(i + 1) == Some(&b'/')) {
                i += 1;
            }
            i += 1;
        } else if ch == b'{' {
            depth += 1;
        } else if ch == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}
