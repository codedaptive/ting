//! Whether a Python node is a property.

use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether `node` is a Python method decorated `@property`, `@cached_property` or `@functools.cached_property`
/// anywhere in the run of `@` lines directly above it (fork `isPythonProperty`, name-matcher.ts:513-520). A trimmed
/// line equal to one of the three is the fork's `^\s*@(?:property|(?:functools\.)?cached_property)\s*$`.
pub fn is_python_property(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    if node.language != Language::Python || node.kind != NodeKind::Method {
        return false;
    }
    let lines = file_lines(ctx, &node.file_path).unwrap_or_default();
    let above = node.start_line.saturating_sub(1) as usize;
    lines[..above.min(lines.len())]
        .iter()
        .rev()
        .map(|line| line.trim())
        .take_while(|line| line.starts_with('@'))
        .any(|line| matches!(line, "@property" | "@cached_property" | "@functools.cached_property"))
}
