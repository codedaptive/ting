//! Grouped integer display for observational JSON fields.
use crate::{diagnostic_number, diagnostic_value_float};
use serde_json::Value;
pub(super) fn diagnostic_value_integer(value: &Value) -> String {
    diagnostic_number(diagnostic_value_float(value))
}
