//! The closing backtick of a template literal (fork frameworks/expo-router.ts:199-222).

/// Byte index of the backtick closing the template that opens at `open`, or `s.len()` when it never closes.
/// `${…}` bodies, and templates nested in them, are skipped. Every delimiter is ASCII, so scanning bytes never
/// mistakes part of a multi-byte character for one, and the index returned is always a char boundary.
pub(crate) fn skip_template(s: &str, open: usize) -> usize {
    let b = s.as_bytes();
    let mut i = open + 1;
    while i < b.len() {
        match b[i] {
            b'\\' => {
                i += 2;
                continue;
            }
            b'`' => return i,
            b'$' if b.get(i + 1) == Some(&b'{') => i = interpolation_end(s, i + 1),
            _ => {}
        }
        i += 1;
    }
    s.len()
}

/// Byte index of the `}` closing the `${` whose `{` is at `open` (or a position at or past `s.len()`), stepping over
/// nested templates.
fn interpolation_end(s: &str, open: usize) -> usize {
    let b = s.as_bytes();
    let mut depth = 0;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            b'`' => i = skip_template(s, i),
            _ => {}
        }
        i += 1;
    }
    i
}
