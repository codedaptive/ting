//! `payload_text`: a hook payload field as text, as the fork's `String(input.prompt || '')`.

use serde_json::Value;

/// JavaScript's `String(value || '')`: a missing or falsy value (`null`, `false`, `0`, `""`) is empty; anything else
/// is JavaScript's string conversion of it.
pub(super) fn payload_text(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) | Some(Value::Bool(false)) => String::new(),
        Some(Value::Number(n)) if n.as_f64() == Some(0.0) => String::new(),
        Some(value) => js_string(value),
    }
}

/// JavaScript's `String(value)` for a parsed JSON value. Array elements that are `null` print as nothing, as
/// `Array.prototype.join` does.
fn js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_number(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| if item.is_null() { String::new() } else { js_string(item) })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// JavaScript's number-to-string: the shortest round-trip digits (Rust's `Display` gives the same), in exponent form
/// `1e+21` / `1e-7` outside `[1e-6, 1e21)`, where JavaScript switches to it. Negative zero prints `0`, as in JavaScript.
fn js_number(n: f64) -> String {
    let magnitude = n.abs();
    if magnitude == 0.0 {
        return "0".into();
    }
    if !(1e-6..1e21).contains(&magnitude) {
        let text = format!("{n:e}");
        return match text.split_once('e') {
            Some((mantissa, exp)) if !exp.starts_with('-') => format!("{mantissa}e+{exp}"),
            _ => text,
        };
    }
    n.to_string()
}
