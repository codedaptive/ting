//! `rust_node_offset`: where a node starts in its file's text.

use resolve_rust_context::rust_lines_of;
use resolve_rust_context::RustCx;
use ::resolve_base::source_text::rust_byte_column;
use ::shared::Node;

/// The byte offset `n` starts at: its byte line start plus its UTF-16 column converted on the original line. A missing
/// source line leaves the supplied column unchanged, as no text can establish a different byte position.
pub fn rust_node_offset(n: &Node, line_starts: &[usize], cx: RustCx) -> usize {
    let line = n.start_line.saturating_sub(1) as usize;
    let lines = rust_lines_of(&n.file_path, cx);
    let column = lines
        .as_ref()
        .and_then(|l| l.get(line))
        .map_or(n.start_column as usize, |l| {
            rust_byte_column(l, n.start_column)
        });
    line_starts.get(line).copied().unwrap_or(0) + column
}
