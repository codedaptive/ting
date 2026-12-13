//! `member_end`: where a member ends, the `k` loop of the fork's `objectMembers` (`src/extraction/vue-options-api.ts`).

use ::source_files::js::index_of;
use super::{match_close, skip_quoted};

/// The offset of the first depth-0 `,` in `s[from..close]` (a `js_view`), or `close`: strings, template literals,
/// comments and bracketed groups are stepped over whole. None when one of them never ends, which ends the fork's
/// member list there.
pub(crate) fn member_end(s: &[u8], from: usize, close: usize) -> Option<usize> {
    let mut k = from;
    while k < close {
        let ch = s[k];
        if ch == b'"' || ch == b'\'' || ch == b'`' {
            k = skip_quoted(s, k)?;
            continue;
        }
        if ch == b'/' && matches!(s.get(k + 1), Some(b'/' | b'*')) {
            // The fork's `end <= 0 ? close : end + 1`: a `//` comment ends past its newline, a `/*` one past `*/`.
            let end = if s[k + 1] == b'/' { index_of(s, b"\n", k) } else { index_of(s, b"*/", k + 2).map(|at| at + 1) };
            k = end.filter(|&e| e > 0).map_or(close, |e| e + 1);
            continue;
        }
        if matches!(ch, b'{' | b'[' | b'(') {
            k = match_close(s, k)? + 1;
            continue;
        }
        if ch == b',' {
            break;
        }
        k += 1;
    }
    Some(k)
}
