//! `resolve_depth`: the walk depth a blast call asked for.

use ::tool_support::handlers::js_number;
use serde_json::Value;

/// Direct dependents and their dependents.
const DEFAULT_DEPTH: u32 = 2;

/// The fork's `resolveDepth` (blast/index.ts): absent is 2; `all`, `full` or `max` in any case is `None`, the full
/// closure; otherwise the value as JavaScript's `Number(String(raw))` reads it, floored, which must be finite and at
/// least 1. A depth past `u32::MAX` walks as `u32::MAX`, deeper than any graph. `Err` is the guidance text.
pub fn resolve_depth(raw: Option<&Value>) -> Result<Option<u32>, String> {
    let Some(raw) = raw else {
        return Ok(Some(DEFAULT_DEPTH));
    };
    let text = js_string(raw);
    if ["all", "full", "max"].iter().any(|word| text.eq_ignore_ascii_case(word)) {
        return Ok(None);
    }
    let depth = js_number(&Value::String(text.clone()));
    if !depth.is_finite() || depth < 1.0 {
        return Err(format!("✗ --depth must be a positive number or \"all\", got \"{text}\""));
    }
    // A float-to-int `as` saturates, which is the cap the doc states.
    Ok(Some(depth.floor() as u32))
}

/// JavaScript's `String(raw)` for the values a depth arrives as: a string as it is, a number in its shortest form
/// (`3`, not `3.0`).
fn js_string(raw: &Value) -> String {
    match raw {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.as_f64().map_or_else(|| number.to_string(), |n| n.to_string()),
        other => other.to_string(),
    }
}
