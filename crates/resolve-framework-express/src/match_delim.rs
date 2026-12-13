//! The delimiter matching an opening one, skipping quoted text (fork 4fdda779
//! src/resolution/frameworks/express.ts:19-37).

/// Byte offset of the `cc` that balances the `oc` at `open`, or `None` when it never closes. A `"`, `'` or backtick
/// starts a literal skipped up to the same quote (a `\` skips the byte after it), so a delimiter inside a string does
/// not count; a backtick's `${...}` is skipped with it, as in the fork. Every delimiter is ASCII, so walking bytes
/// finds the same matches the fork's UTF-16 walk does. The depth is signed: a `cc` before any `oc` takes it below
/// zero, as in the fork, rather than closing.
pub(crate) fn match_delim(s: &str, open: usize, oc: u8, cc: u8) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0isize;
    let mut i = open;
    while i < b.len() {
        let ch = b[i];
        if matches!(ch, b'"' | b'\'' | b'`') {
            i += 1;
            while i < b.len() && b[i] != ch {
                if b[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
        } else if ch == oc {
            depth += 1;
        } else if ch == cc {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}
