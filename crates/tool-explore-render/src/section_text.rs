//! The file section's markdown, including a prove-it back-reference when source is already held.
use tool_explore_budget::FileSection;
pub(crate) fn section_text(s: &FileSection) -> String {
    let mut lines = vec![s.header.clone(), String::new()];
    if !s.pointer.is_empty() {
        lines.extend([s.pointer.clone(), String::new()]);
    }
    if !s.body.is_empty() {
        lines.extend([format!("```{}", s.language), s.body.clone(), "```".into(), String::new()]);
    }
    lines.join("\n")
}
