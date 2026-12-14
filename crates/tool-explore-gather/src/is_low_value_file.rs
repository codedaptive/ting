//! Explore's broad test/example guard plus the icon and i18n ranking signals.
use ::shared_files::is_test_file;
pub fn is_low_value_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    is_test_file(path)
        || lower.starts_with("__test__/")
        || lower.contains("/__test__/")
        || lower
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|s| matches!(s, "icon" | "icons" | "i18n"))
}
