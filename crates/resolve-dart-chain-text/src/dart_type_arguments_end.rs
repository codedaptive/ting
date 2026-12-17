//! `dart_type_arguments_end`: the `>` closing a Dart type argument list.

use shared_text::is_js_whitespace as is_js_space;

/// How far a type argument list is read for its `>`, in bytes (the fork's 400 UTF-16 units: the same on ASCII). A
/// written type argument list is short; a `<` with no `>` this near is a comparison.
const REACH: usize = 400;

/// The byte offset of the `>` closing the Dart type argument list opened at `open` (fork `dartTypeArgumentsEnd`,
/// `name-matcher.ts:6027-6036`): one followed, past spaces within the next three characters, by a call, a member, a
/// `>` or a `?`, which a comparison's `<` never is. `None` for any other `>`, for a `;`, `{`, `}` or `=` first, or
/// when no `>` closes it within `REACH`.
pub fn dart_type_arguments_end(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0i64;
    for k in (open..bytes.len()).take_while(|k| k - open < REACH) {
        match bytes[k] {
            b'<' => depth += 1,
            b'>' => {
                depth -= 1;
                if depth == 0 {
                    let after = text[k + 1..].chars().take(3).find(|&c| !is_js_space(c));
                    return matches!(after, Some('(' | '.' | '>' | '?')).then_some(k);
                }
            }
            b';' | b'{' | b'}' | b'=' => return None,
            _ => {}
        }
    }
    None
}
