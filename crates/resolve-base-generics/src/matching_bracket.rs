//! `matching_bracket`: the bracket that closes the one at `open`.

use super::is_closer::is_closer;
use super::is_opener::is_opener;

/// The index of the bracket closing the one at `open`, or `None`. A `[...]` list counts only square brackets and
/// parentheses (Scala's bounds `B >: A` and `A <: AnyRef` are not angle brackets), a `<...>` list skips the `->` and
/// `=>` inside its bounds, and a `{` or `;` ends the search: the list never closed.
pub(super) fn matching_bracket(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let angle = bytes[open] == b'<';
    let closer = match bytes[open] {
        b'<' => b'>',
        b'[' => b']',
        _ => b')',
    };
    let mut depth = 0i32;
    for (i, &c) in bytes.iter().enumerate().skip(open) {
        if c == b'{' || c == b';' {
            return None;
        }
        if is_opener(c, angle) {
            depth += 1;
        } else if is_closer(c, angle, i.checked_sub(1).map(|p| bytes[p])) {
            depth -= 1;
            if depth == 0 {
                return (c == closer).then_some(i);
            }
        }
    }
    None
}
