//! `confidence_json`: an edge's confidence as `JSON.stringify` writes it.

use serde_json::{Number, Value};

/// Largest magnitude up to which every integer is exact in an f64 (2^53), so it prints as an integer either way.
const EXACT_INTEGER_LIMIT: f64 = 9_007_199_254_740_992.0;

/// A finite integral value within 2^53 as a JSON integer (`JSON.stringify` prints `1`, not `1.0`; `-0` prints `0`);
/// NaN and the infinities as `null`, as `JSON.stringify` writes them; any other value as the f64.
pub fn confidence_json(confidence: f64) -> Value {
    if confidence.fract() == 0.0 && confidence.abs() <= EXACT_INTEGER_LIMIT {
        return Value::from(confidence as i64);
    }
    Number::from_f64(confidence).map_or(Value::Null, Value::Number)
}
