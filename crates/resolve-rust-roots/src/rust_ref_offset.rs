//! `rust_ref_offset`: where a reference is in its file's text.

use resolve_rust_context::rust_uses_of;
use resolve_rust_context::rust_lines_of;
use resolve_rust_context::RustCx;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;

/// The byte offset of `r` in its file's text: its byte line start plus its UTF-16 column converted on the original
/// line (the fork's `rustRefOffset`, adapted to byte-based scans). Stored coordinates are unchanged.
pub fn rust_ref_offset(r: &UnresolvedRef, cx: RustCx) -> usize {
    let uses = rust_uses_of(&r.file_path, cx);
    let line = r.line.saturating_sub(1) as usize;
    let lines = rust_lines_of(&r.file_path, cx);
    let column = lines
        .as_ref()
        .and_then(|l| l.get(line))
        .map_or(r.column as usize, |l| rust_byte_column(l, r.column));
    uses.line_starts.get(line).copied().unwrap_or(0) + column
}
