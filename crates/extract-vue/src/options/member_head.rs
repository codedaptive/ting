//! `member_head`: the head regex of the fork's `objectMembers` (`src/extraction/vue-options-api.ts`), by hand.

use ::source_files::js::is_js_space;
use super::MemberKey;

/// The fork's `^(?:(?:async|get|set)\s+(?=[\w$'"[]))?\*?\s*(?:([A-Za-z_$][\w$]*)|(['"])((?:(?!\2).)*)\2|(\[)|(\.\.\.))`
/// matched at the start of `view[at..close]` (`units` is the same text in UTF-16, for the quoted key): the head's
/// length and its key, or None. Its lookahead and backreference have no `regex` form, so the match is written out,
/// trying the `async`/`get`/`set` prefix first and the head without it after, as the regex backtracks.
pub(crate) fn member_head(units: &[u16], view: &[u8], at: usize, close: usize) -> Option<(usize, MemberKey)> {
    let text = view.get(at..close)?;
    prefix_end(text).and_then(|p| key(units, text, at, p)).or_else(|| key(units, text, at, 0))
}

/// Past `async`, `get` or `set`, the spaces after it, when what follows them may start a key.
fn prefix_end(text: &[u8]) -> Option<usize> {
    let word = [&b"async"[..], b"get", b"set"].into_iter().find(|w| text.starts_with(w))?;
    let spaces = text[word.len()..].iter().take_while(|&&b| is_js_space(b)).count();
    let next = *text.get(word.len() + spaces)?;
    let starts_key = next.is_ascii_alphanumeric() || matches!(next, b'_' | b'$' | b'\'' | b'"' | b'[');
    (spaces > 0 && starts_key).then_some(word.len() + spaces)
}

/// The rest of the head from `p`: an optional `*`, spaces, then the key.
fn key(units: &[u16], text: &[u8], at: usize, mut p: usize) -> Option<(usize, MemberKey)> {
    if text.get(p) == Some(&b'*') {
        p += 1;
    }
    while text.get(p).is_some_and(|&b| is_js_space(b)) {
        p += 1;
    }
    let first = *text.get(p)?;
    if first.is_ascii_alphabetic() || first == b'_' || first == b'$' {
        let rest = text[p + 1..].iter().take_while(|&&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$');
        let end = p + 1 + rest.count();
        return Some((end, MemberKey::Named(String::from_utf8_lossy(&text[p..end]).into_owned())));
    }
    if first == b'\'' || first == b'"' {
        // `.` stops at a line terminator, so a key's closing quote must be on its line.
        let quote = u16::from(first);
        let body = units.get(at + p + 1..at + text.len())?;
        let len = body.iter().position(|&u| u == quote || matches!(u, 0x0A | 0x0D | 0x2028 | 0x2029))?;
        if body[len] != quote {
            return None;
        }
        return Some((p + len + 2, MemberKey::Named(String::from_utf16_lossy(&body[..len]))));
    }
    if first == b'[' {
        return Some((p + 1, MemberKey::Computed));
    }
    text[p..].starts_with(b"...").then_some((p + 3, MemberKey::Spread))
}
