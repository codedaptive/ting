//! `go_declaration_text`: the source a Go type declaration starts with (fork 4fdda779,
//! callback-synthesizer.ts:1024-1028, `goDeclarationText`).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

/// The node's first line and the two after it, for a list that wraps, joined by `\n` (fewer at the end of the
/// file); empty when the file cannot be read. Lines are 1-indexed.
pub(crate) fn go_declaration_text(n: &Node, ctx: &dyn ResolutionContext) -> String {
    let Some(lines) = ctx.read_lines(&n.file_path) else {
        return String::new();
    };
    let first = n.start_line.saturating_sub(1) as usize;
    lines.iter().skip(first).take(3).map(String::as_str).collect::<Vec<_>>().join("\n")
}
