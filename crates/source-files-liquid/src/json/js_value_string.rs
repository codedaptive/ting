//! `js_value_string`: JavaScript's `String(value)` for a value `JSON.parse` gives.

use ::shared::js_number_string;

use super::{JsonKind, JsonValue};

/// How deep nested arrays are joined. JavaScript joins deeper, until its stack runs out; past this depth an array
/// is written as empty, so a hostile text cannot overflow ours.
const MAX_ARRAY_DEPTH: usize = 256;

/// The value at `at` in `values` (`parse_json`'s list) as a template literal writes it: a string as itself (a lone
/// surrogate as U+FFFD), a number as `js_number_string` writes it, `true`, `false`, `null`, an object as
/// `[object Object]`, and an array as its elements joined with `,`, a `null` element as nothing.
pub fn js_value_string(values: &[JsonValue], at: usize) -> String {
    write(values, at, 0)
}

fn write(values: &[JsonValue], at: usize, depth: usize) -> String {
    match &values[at].kind {
        JsonKind::String(text) => String::from_utf16_lossy(text),
        JsonKind::Number(text) => js_number_string(text.parse::<f64>().unwrap_or(0.0)),
        JsonKind::Bool(b) => b.to_string(),
        JsonKind::Null => "null".to_string(),
        JsonKind::Object(_) => "[object Object]".to_string(),
        JsonKind::Array(_) if depth >= MAX_ARRAY_DEPTH => String::new(),
        JsonKind::Array(items) => items
            .iter()
            .map(|&item| match values[item].kind {
                JsonKind::Null => String::new(),
                _ => write(values, item, depth + 1),
            })
            .collect::<Vec<_>>()
            .join(","),
    }
}
