//! `dart_opening`: the bracket opening the one that closes at an offset.

/// The byte offset of the `open` bracket matching the `close` one at `at`, read backwards (fork `dartOpening`,
/// `name-matcher.ts:5570-5578`); `None` when it is not within `limit` bytes (the fork counts UTF-16 units: the same
/// on ASCII). Read for `<`, a `;`, `{`, `}` or `=` on the way ends the search: a type argument list holds none.
pub(crate) fn dart_opening(text: &str, at: usize, open: char, close: char, limit: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0i64;
    for k in (0..=at).rev().take_while(|k| at - k < limit) {
        let Some(c) = bytes.get(k).copied().map(char::from) else {
            continue;
        };
        if c == close {
            depth += 1;
        } else if c == open {
            depth -= 1;
            if depth == 0 {
                return Some(k);
            }
        } else if open == '<' && matches!(c, ';' | '{' | '}' | '=') {
            return None;
        }
    }
    None
}
