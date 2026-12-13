//! Whether a Python node is a property.

use shared_model::Language;
use shared_model::NodeKind;

/// Whether the declaration is a Python method decorated `@property`, `@cached_property` or `@functools.cached_property`
/// anywhere in the run of `@` lines directly above it (fork `isPythonProperty`, name-matcher.ts:513-520). A trimmed
/// line equal to one of the three is the fork's `^\s*@(?:property|(?:functools\.)?cached_property)\s*$`.
pub fn is_python_property(
    language: Language,
    kind: NodeKind,
    start_line: u32,
    read: impl FnOnce() -> Option<std::sync::Arc<[String]>>,
) -> bool {
    if language != Language::Python || kind != NodeKind::Method {
        return false;
    }
    let lines = read().unwrap_or_default();
    let above = start_line.saturating_sub(1) as usize;
    lines[..above.min(lines.len())]
        .iter()
        .rev()
        .map(|line| line.trim())
        .take_while(|line| line.starts_with('@'))
        .any(|line| matches!(line, "@property" | "@cached_property" | "@functools.cached_property"))
}
