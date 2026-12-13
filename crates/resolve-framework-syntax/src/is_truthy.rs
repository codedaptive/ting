//! JavaScript truthiness of a `package.json` value, shared by Svelte and Astro detection (fork 4fdda779
//! src/resolution/frameworks/svelte.ts:60 and astro.ts:38).

use serde_json::Value;

/// `""`, `false`, `0` and `null` are falsy; objects and arrays are truthy.
pub fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}
