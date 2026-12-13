//! Defensive numeric display input, confined to observational diagnostics.
use serde_json::Value;
pub(super) fn diagnostic_value_float(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}
