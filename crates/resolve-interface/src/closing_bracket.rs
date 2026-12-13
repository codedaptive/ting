//! `closing_bracket`: where a bracket group ends (4fdda779, override-parameters.ts:392-402).

use crate::closing_quote::closing_quote;

/// The index of the bracket closing the `(`, `[` or `{` at `open` in `text`, string and character literals skipped;
/// `None` when it is not closed.
pub(crate) fn closing_bracket(text: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < text.len() {
        match text[i] {
            b'"' | b'\'' => i = closing_quote(text, i),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}
