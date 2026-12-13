//! Defensive text display input, confined to observational diagnostics.
use serde_json::Value;
pub(super) fn diagnostic_value_text(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}
