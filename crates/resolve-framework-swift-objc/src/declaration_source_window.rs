//! The declaration line and its preceding attribute lines, when source is readable.

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

// Probe three preceding lines, matching the fork's bounded window for attributes on separate lines.
const SOURCE_PROBE_LINES: usize = 3;

pub(crate) fn declaration_source_window(node: &Node, ctx: &dyn ResolutionContext) -> String {
    let Some(content) = ctx.read_file(&node.file_path) else {
        return String::new();
    };
    let line = usize::try_from(node.start_line).unwrap_or(usize::MAX);
    content
        .replace("\r\n", "\n")
        .split('\n')
        .skip(line.saturating_sub(1 + SOURCE_PROBE_LINES))
        .take(line.min(1 + SOURCE_PROBE_LINES))
        .collect::<Vec<_>>()
        .join("\n")
}
