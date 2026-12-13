//! `edge_confidence`: an edge's recorded confidence as a number.

use serde_json::Value;

/// The fork's `Number(COALESCE(json_extract(metadata, '$.confidence'), 1))`: null or absent is 1, a boolean 1 or 0,
/// a string is its trimmed Rust `f64` parse (blank is 0, unparsable NaN; JavaScript's
/// `Number` accepts other spellings), an object or array NaN.
pub fn edge_confidence(value: Option<&Value>) -> f64 {
    match value {
        None | Some(Value::Null) => 1.0,
        Some(Value::Bool(flag)) => f64::from(u8::from(*flag)),
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(text)) => match text.trim() {
            "" => 0.0,
            trimmed => trimmed.parse().unwrap_or(f64::NAN),
        },
        Some(Value::Array(_) | Value::Object(_)) => f64::NAN,
    }
}
