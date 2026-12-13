//! `literal_end`: the string and character literal alternatives of the fork's C/C++ comment-and-literal regexes.

use source_files_js::is_word;

/// Past the string or character literal starting at `at`, or None when none starts there. These are the fork's
/// `"(?:\\[\s\S]|[^"\\])*(?:"|$)` and `(?<!\w)(?:u8|[LuU])?'(?:\\[\s\S]|[^'\\])*(?:'|$)`: a literal runs to its
/// closing quote across lines, a `\` escaping the unit after it, or to the end of the text; one whose last unit is
/// a lone `\` does not match. A character literal needs no word unit right before it (so the digit separator in
/// `1'000` starts none) and may carry a `u8`, `L`, `u` or `U` prefix.
pub fn literal_end(view: &[u8], at: usize) -> Option<usize> {
    let quote_at = if view.get(at) == Some(&b'"') {
        at
    } else {
        if at > 0 && is_word(view[at - 1]) {
            return None;
        }
        if view[at..].starts_with(b"u8'") {
            at + 2
        } else if matches!(view.get(at), Some(b'L' | b'u' | b'U')) && view.get(at + 1) == Some(&b'\'') {
            at + 1
        } else if view.get(at) == Some(&b'\'') {
            at
        } else {
            return None;
        }
    };
    let quote = view[quote_at];
    let mut i = quote_at + 1;
    loop {
        match view.get(i) {
            None => return Some(view.len()),
            Some(b'\\') if i + 1 < view.len() => i += 2,
            Some(b'\\') => return None,
            Some(&c) if c == quote => return Some(i + 1),
            Some(_) => i += 1,
        }
    }
}
