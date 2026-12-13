//! Unique delimiter for a file source section and final whole-section truncation.
pub fn file_section_header(path: &str, suffix: &str) -> String {
    if suffix.is_empty() {
        format!("**`{path}`**")
    } else {
        format!("**`{path}`** — {suffix}")
    }
}
