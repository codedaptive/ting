//! A pointer names current source already delivered in the same conversation.
use crate::format_spans;
use tool_explore_session::ExploreLineRange;
pub fn format_back_reference(
    path: &str,
    covered: &[ExploreLineRange],
    symbols: &[String],
    partial: bool,
) -> String {
    let mut names = symbols.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    if symbols.len() > 5 {
        names.push_str(&format!(", +{} more", symbols.len() - 5));
    }
    let symbol_part = if names.is_empty() { String::new() } else { format!(" ({names})") };
    let tail = if partial {
        " — unchanged on disk since, so that copy is still exact. Only the NEW lines are shown below; scroll back for the rest. Do NOT Read this file."
    } else {
        " — unchanged on disk since, so that copy is still exact and is not repeated here. Use it from your context; do NOT Read this file."
    };
    format!(
        "> **Already sent earlier in this conversation:** `{path}` {}{symbol_part}{tail}",
        format_spans(covered)
    )
}
