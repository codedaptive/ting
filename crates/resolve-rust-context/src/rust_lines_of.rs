//! `rust_lines_of`: a file's lines, read once per memo.

use std::sync::Arc;

use resolve_base_model::context::file_lines;
use crate::rust_cx::RustCx;

/// The lines of `file_path` as written (the fork's `getFileLines`), read once per memo; `None` for a file the context
/// cannot read.
pub fn rust_lines_of(file_path: &str, cx: RustCx) -> Option<Arc<[String]>> {
    if let Some(hit) = cx.memo.lines.get(file_path) {
        return hit;
    }
    cx.memo.lines.put(file_path.to_string(), file_lines(cx.ctx, file_path))
}
