//! `js_truthy`: whether JavaScript reads a parsed JSON value as true.

use source_data::{JsonKind, JsonValue};
/// Whether `value`, as `JSON.parse` would give it, is truthy in JavaScript: a non-empty string, a number other than
/// zero (an unparsable number text counts as zero), `true`, and every object and array, empty or not.
pub fn js_truthy(value: &JsonValue) -> bool {
    match &value.kind {
        JsonKind::String(text) => !text.is_empty(),
        JsonKind::Number(text) => text.parse::<f64>().is_ok_and(|n| n != 0.0),
        JsonKind::Bool(b) => *b,
        JsonKind::Null => false,
        JsonKind::Object(_) | JsonKind::Array(_) => true,
    }
}
