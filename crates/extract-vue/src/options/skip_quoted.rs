//! `skip_quoted`: the fork's `skipQuoted` (`src/extraction/vue-options-api.ts`).

use super::match_close;

/// The offset just past the string or template literal whose opening quote (`'`, `"` or `` ` ``) is at `at` in
/// `s` (a `js_view`): a `\` escapes the next unit, and a template literal's `${…}` runs to its `match_close`.
/// None when it never ends.
pub(crate) fn skip_quoted(s: &[u8], at: usize) -> Option<usize> {
    let quote = s[at];
    let mut i = at + 1;
    while i < s.len() {
        let ch = s[i];
        if ch == b'\\' {
            i += 2;
            continue;
        }
        if quote == b'`' && ch == b'$' && s.get(i + 1) == Some(&b'{') {
            i = match_close(s, i + 1)? + 1;
            continue;
        }
        if ch == quote {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}
