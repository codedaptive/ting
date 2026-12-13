//! JavaScript depth parsing and clamping for the impact command.

use cli_nav_support::js_parse_int;

/// Uses the fork's default of 2 for missing or empty input; parsed numbers clamp to 1–10, while NaN stays NaN.
pub fn impact_depth(value: Option<&str>) -> f64 {
    js_parse_int(value.filter(|value| !value.is_empty()).unwrap_or("2")).clamp(1.0, 10.0)
}
