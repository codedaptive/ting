//! The lexing helpers of the fork's `cpp-macro-methods.ts`, on a `js_view` with UTF-16 offsets.

use ::extract_base::cppmacro::text::block_comment_end;
use ::source_model::js::index_of;
use ::source_model::js::is_js_space;
use ::source_model::js::is_word;

/// The end of the ASCII identifier (`[A-Za-z_]\w*`) starting at `at` in `view`, or None when none starts there.
pub(crate) fn ident_end(view: &[u8], at: usize) -> Option<usize> {
    let first = *view.get(at)?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    Some(at + 1 + view[at + 1..].iter().take_while(|&&b| is_word(b)).count())
}

/// Past the string or character literal whose quote is at `quote` in `view`: past its closing quote, or past the
/// newline that ends it unclosed (a `\` skips the unit after it); the text's length at the latest.
pub(crate) fn literal_close(view: &[u8], quote: usize) -> usize {
    let q = view[quote];
    let mut j = quote + 1;
    while j < view.len() && view[j] != q && view[j] != b'\n' {
        j += if view[j] == b'\\' { 2 } else { 1 };
    }
    view.len().min(j + 1)
}

/// The offset of the `close` that matches the `open` at `from` in `view`, nested pairs and string and character
/// literals inside skipped; None when the text ends first.
pub(crate) fn matching(view: &[u8], from: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = from;
    while i < view.len() {
        let c = view[i];
        if c == b'"' || c == b'\'' {
            i = literal_close(view, i) - 1;
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Past the JavaScript whitespace (`\s`, the non-ASCII spaces too) at `at` in `view`.
pub(crate) fn skip_blank(view: &[u8], at: usize) -> usize {
    at + view.get(at..).map_or(0, |rest| rest.iter().take_while(|&&b| is_js_space(b)).count())
}

/// Past the whitespace and comments at `at` in `view`; a `//` comment ends at its newline (no continuation).
pub(crate) fn skip_blank_and_comments(view: &[u8], at: usize) -> usize {
    let mut i = at;
    loop {
        i = skip_blank(view, i);
        let rest = view.get(i..).unwrap_or_default();
        if rest.starts_with(b"//") {
            i = index_of(view, b"\n", i).unwrap_or(view.len());
        } else if rest.starts_with(b"/*") {
            i = block_comment_end(view, i + 2);
        } else {
            return i;
        }
    }
}
