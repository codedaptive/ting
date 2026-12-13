//! `line_comment_end`: where a C++ `//` comment ends (the fork's `lineCommentEnd`).

use ::source_files::js::index_of;

/// The end of a `//` comment whose text starts at or before `from` in `view`: the offset of its newline, a `\` at a
/// line's end (before a `\r` too) carrying it on to the next line; the text's length when no newline ends it.
pub fn line_comment_end(view: &[u8], from: usize) -> usize {
    let mut i = from;
    loop {
        let Some(nl) = index_of(view, b"\n", i) else {
            return view.len();
        };
        let mut k = nl.checked_sub(1);
        if k.is_some_and(|k| view[k] == b'\r') {
            k = k.and_then(|k| k.checked_sub(1));
        }
        if k.is_none_or(|k| view[k] != b'\\') {
            return nl;
        }
        i = nl + 1;
    }
}
