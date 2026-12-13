//! Human-readable context source size.
use tool_explore_decimal::{js_fixed, FixedPrecision};
pub fn format_bytes(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} bytes")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", js_fixed(bytes as f64 / 1024.0, FixedPrecision::One))
    } else {
        format!("{} MB", js_fixed(bytes as f64 / (1024.0 * 1024.0), FixedPrecision::One))
    }
}
