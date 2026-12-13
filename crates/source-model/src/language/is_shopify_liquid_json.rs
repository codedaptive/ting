//! `is_shopify_liquid_json`: a Shopify OS 2.0 JSON template or section group.

use super::shopify_theme_root;

/// The theme folders that hold section references.
const TEMPLATE_FOLDERS: [&str; 2] = ["templates", "sections"];

/// Check a template or section path using a caller-supplied theme marker lookup.
pub fn is_shopify_liquid_json(file_path: &str, exists: impl Fn(&str) -> bool) -> bool {
    is_template_json(file_path) && shopify_theme_root(file_path, exists, Some(&TEMPLATE_FOLDERS)).is_some()
}

/// The fork's `/(^|\/)(templates|sections)\/.+\.json$/i`: a `.json` path with a `templates` or `sections` segment
/// before at least one more character. Its `.` does not cross a newline, so neither does the tail here.
fn is_template_json(file_path: &str) -> bool {
    if !file_path.to_lowercase().ends_with(".json") {
        return false;
    }
    let segments: Vec<&str> = file_path.split('/').collect();
    segments.iter().enumerate().any(|(i, segment)| {
        let tail = segments[i + 1..].join("/");
        TEMPLATE_FOLDERS
            .iter()
            .any(|folder| folder.eq_ignore_ascii_case(segment))
            && tail.len() > ".json".len()
            && !tail.contains('\n')
    })
}
