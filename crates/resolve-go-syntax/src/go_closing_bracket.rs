//! `go_closing_bracket`: where a bracket of Go source closes, past strings, runes and comments.

/// The offset of the bracket closing the one at `open`, counting `(`, `[` and `{` alike and skipping Go strings,
/// runes, raw strings and comments; `None` when it does not close (fork `goClosingBracket`,
/// `src/resolution/name-matcher.ts:26709-26730`, which says -1). A quoted string ends at its quote or its line's end.
pub fn go_closing_bracket(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0i64;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            quote @ (b'"' | b'\'') => {
                i += 1;
                while i < bytes.len() && bytes[i] != quote && bytes[i] != b'\n' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'`' => i = find_from(text, "`", i + 1)?,
            b'/' if bytes.get(i + 1) == Some(&b'/') => i = find_from(text, "\n", i)?,
            b'/' if bytes.get(i + 1) == Some(&b'*') => i = find_from(text, "*/", i + 2)? + 1,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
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

/// The offset of the first `pattern` at or after `from`.
fn find_from(text: &str, pattern: &str, from: usize) -> Option<usize> {
    text.get(from..)?.find(pattern).map(|p| p + from)
}
