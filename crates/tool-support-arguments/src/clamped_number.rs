//! `clamped_number`: a numeric argument with a default, clamped.

use serde_json::{Map, Value};

use crate::js_number::js_number;

/// The fork's `clamp(Number(args[key]) || fallback, min, max)`: the argument read as JavaScript's `Number()` reads
/// it (`js_number`), `fallback` when it is absent, null, zero or not a number, then held to `min..=max`. The fork's
/// callers, callees and impact handlers write `(args.limit as number) || 20`, which for a string that is not a
/// number gives NaN rather than the fallback; here every handler takes the fallback, an argument no schema-following
/// client sends.
pub fn clamped_number(args: &Map<String, Value>, key: &str, fallback: f64, min: f64, max: f64) -> f64 {
    let value = match args.get(key) {
        None | Some(Value::Null) => fallback,
        Some(value) => js_number(value),
    };
    let value = if value.is_nan() || value == 0.0 { fallback } else { value };
    value.clamp(min, max)
}
