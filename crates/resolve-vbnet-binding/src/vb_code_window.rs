//! `vb_code_window`: a few of a VB.NET file's code lines joined into one.

use resolve_base_model::context::ResolutionContext;

use resolve_vbnet_source::vb_code_lines;

/// `file`'s code lines (see `vb_code_lines`) from 0-based `start` up to, not including, `end`, joined with a space:
/// the fork's `codeLines(file).slice(start, end).join(' ')`, which reads a declaration over its wrapped lines. Bounds
/// past the end are cut to it, as `slice` cuts them.
pub(crate) fn vb_code_window(file: &str, start: usize, end: usize, ctx: &dyn ResolutionContext) -> String {
    let lines = vb_code_lines(file, ctx);
    let end = end.min(lines.len());
    lines.get(start.min(end)..end).unwrap_or_default().join(" ")
}
