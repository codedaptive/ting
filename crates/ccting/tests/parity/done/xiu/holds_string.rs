//! Whether an answer carries a string anywhere, for the values the spec names but does not place.
use serde_json::Value;

/// True when `text` is a string anywhere inside `value`.
pub fn holds_string(value: &Value, text: &str) -> bool {
    match value {
        Value::String(string) => string == text,
        Value::Array(items) => items.iter().any(|item| holds_string(item, text)),
        Value::Object(map) => map.values().any(|item| holds_string(item, text)),
        _ => false,
    }
}
