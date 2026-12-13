//! `match_close`: the fork's `matchClose` (`src/extraction/vue-options-api.ts`).

use ::source_files::js::index_of;
use super::skip_quoted;

/// The offset of the bracket that closes the `{`, `[` or `(` at `open` in `s` (a `js_view`), counting all three
/// kinds alike, outside strings and template literals (`skip_quoted`), `//` comments and `/* … */` comments.
/// None when it never closes, or when a string in the way never ends.
pub(crate) fn match_close(s: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0i64;
    let mut i = open;
    while i < s.len() {
        let ch = s[i];
        if ch == b'"' || ch == b'\'' || ch == b'`' {
            i = skip_quoted(s, i)?;
            continue;
        }
        if ch == b'/' && s.get(i + 1) == Some(&b'/') {
            i = index_of(s, b"\n", i).map_or(s.len(), |nl| nl + 1);
            continue;
        }
        if ch == b'/' && s.get(i + 1) == Some(&b'*') {
            i = index_of(s, b"*/", i + 2).map_or(s.len(), |close| close + 2);
            continue;
        }
        if matches!(ch, b'{' | b'[' | b'(') {
            depth += 1;
        } else if matches!(ch, b'}' | b']' | b')') {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}
