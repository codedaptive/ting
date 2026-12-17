//! `declaration_text`: a declarator's own source text (4fdda779 frameworks/react.ts:832-840).

use ::resolve_base_model::context::{file_lines, ResolutionContext};
use ::shared_model::Node;

use ::resolve_base_text::rust_byte_column;

/// The node's lines, the last cut at its end column (when it has one) and the first from its start column: `B =
/// lazy(…)` in `const A = lazy(…), B = lazy(…)`. Columns count UTF-16 units, as the fork's do. Empty when the file
/// has none of its lines.
pub fn declaration_text(node: &Node, ctx: &dyn ResolutionContext) -> String {
    let index = |n: u32| usize::try_from(n).unwrap_or(usize::MAX);
    let all = file_lines(ctx, &node.file_path).unwrap_or_default();
    let first = index(node.start_line).saturating_sub(1);
    let Some(lines) = all
        .get(first..index(node.end_line).min(all.len()))
        .filter(|l| !l.is_empty())
    else {
        return String::new();
    };
    let mut lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let last = lines.len() - 1;
    if node.end_column > 0 {
        lines[last] = &lines[last][..rust_byte_column(lines[last], node.end_column)];
    }
    lines[0] = &lines[0][rust_byte_column(lines[0], node.start_column)..];
    lines.join("\n")
}
