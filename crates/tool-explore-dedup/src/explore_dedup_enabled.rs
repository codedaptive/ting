//! Dedup requires host opt-in: a socket need not be a conversation boundary.
use ::search::search::is_js_whitespace;

/// Match the host's JavaScript trim/lowercase policy; Rust's `trim` treats NEL and BOM differently.
pub fn explore_dedup_enabled(value: Option<&str>) -> bool {
    value.is_some_and(|s| {
        matches!(s.trim_matches(is_js_whitespace).to_lowercase().as_str(), "1" | "true" | "on" | "yes")
    })
}
