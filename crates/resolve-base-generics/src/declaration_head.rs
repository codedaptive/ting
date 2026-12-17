//! `declaration_head`: the text a declaration's type parameters are read from.

use ::shared_model::Node;

/// How far past a declaration's first line its head can run: a parameter list may take a line per parameter.
const HEAD_LINES: usize = 40;

/// The declaration's lines from its first, at most `HEAD_LINES` of them and none past its end, joined with newlines.
pub(super) fn declaration_head(node: &Node, lines: &[String]) -> String {
    let first = (node.start_line as usize).saturating_sub(1);
    let last = (node.end_line as usize)
        .min(first + HEAD_LINES)
        .min(lines.len());
    lines.get(first..last.max(first)).unwrap_or(&[]).join("\n")
}
