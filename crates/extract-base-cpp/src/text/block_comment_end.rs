//! `block_comment_end`: past a C++ `/* … */` comment.

use ::source_files::js::index_of;

/// Past the `*/` at or after `from` in `view` (`from` just after the `/*`); the text's length when the comment is
/// not closed. The fork's `end < 0 ? n : end + 2`.
pub fn block_comment_end(view: &[u8], from: usize) -> usize {
    index_of(view, b"*/", from).map_or(view.len(), |end| end + 2)
}
