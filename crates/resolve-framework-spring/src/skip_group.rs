//! Skipping a bracketed group or a quoted literal (fork 4fdda779 src/resolution/frameworks/java.ts:591-624).

/// The byte offset past the string or char literal (or `"""` text block) opening at `i`; `None` when it never
/// closes. A plain literal ends at a newline, as Java's and Kotlin's do.
fn skip_quoted(s: &str, i: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let quote = *bytes.get(i)?;
    if s[i..].starts_with("\"\"\"") {
        return s[i + 3..].find("\"\"\"").map(|end| i + 3 + end + 3);
    }
    let mut j = i + 1;
    while j < bytes.len() {
        match bytes[j] {
            b'\\' => j += 1,
            b'\n' => return None,
            c if c == quote => return Some(j + 1),
            _ => {}
        }
        j += 1;
    }
    None
}

/// The byte offset past the group opening at `i` (`(`, `[`, `{`, any other byte closing at `>`), nested groups and
/// literals inside it included; `None` when it never closes. Inside `<...>` a `'` opens no literal, since a type
/// argument list never holds one.
pub(crate) fn skip_group(s: &str, i: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let open = *bytes.get(i)?;
    let close = match open {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        _ => b'>',
    };
    // Signed, as the fork's: a closer met before any opener takes the depth below zero, never to zero.
    let mut depth = 0i64;
    let mut j = i;
    while j < bytes.len() {
        let c = bytes[j];
        if c == b'"' || (c == b'\'' && open != b'<') {
            j = skip_quoted(s, j)? - 1;
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(j + 1);
            }
        }
        j += 1;
    }
    None
}
