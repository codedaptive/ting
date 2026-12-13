//! Name at most six definitions in a source hole, keeping the path and line usable as follow-up targets.
use crate::ElidedSymbolRef;
pub fn format_gap_marker(path: &str, elided: &[ElidedSymbolRef]) -> String {
    if elided.is_empty() {
        return "\n\n... (gap) ...\n\n".into();
    }
    let mut names = elided
        .iter()
        .take(6)
        .map(|s| format!("{} ({path}:{})", s.name, s.start_line))
        .collect::<Vec<_>>()
        .join(", ");
    if elided.len() > 6 {
        names.push_str(&format!(", +{} more", elided.len() - 6));
    }
    format!("\n\n... (gap: {names}) ...\n\n")
}
