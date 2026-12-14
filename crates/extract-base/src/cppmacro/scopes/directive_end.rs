//! `directive_end`: a preprocessor line, as the brace scanner reads it.

use super::super::text::{block_comment_end, line_comment_end};
use super::{is_scan_blank, quoted_end, scope_word_end};

/// The directive whose `#` is at `hash` in `view`: its name (`if`, `endif`; empty when no identifier follows the
/// `#` and its blanks) and the offset of the newline that ends it. It runs through `\` continuations and comments;
/// only `"` strings are skipped in it, as an apostrophe in `#error Don't …` is no character literal.
pub(crate) fn directive_end(view: &[u8], hash: usize) -> (&[u8], usize) {
    let n = view.len();
    let mut j = hash + 1;
    while j < n && is_scan_blank(view[j]) {
        j += 1;
    }
    let name = scope_word_end(view, j).map_or(&view[j..j], |end| &view[j..end]);
    while j < n {
        let d = view[j];
        if d == b'\n' {
            let mut k = j - 1;
            if view[k] == b'\r' {
                k -= 1;
            }
            if view[k] != b'\\' {
                break;
            }
            j += 1;
        } else if d == b'/' && view.get(j + 1) == Some(&b'/') {
            j = line_comment_end(view, j + 2);
        } else if d == b'/' && view.get(j + 1) == Some(&b'*') {
            j = block_comment_end(view, j + 2);
        } else if d == b'"' {
            j = quoted_end(view, j);
        } else {
            j += 1;
        }
    }
    (name, j)
}
