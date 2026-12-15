//! `node_wire_offset`: the `--offset` number as `node` receives it, and the reply text that undoes the
//! stand-in for +Infinity.

use ::shared_text::js_number_string;
use serde_json::Value;

/// The offset to send, and the `(from, to)` pair to replace once in the reply's first text. The tool reads a NaN
/// offset as no offset, so NaN sends nothing. JSON has no Infinity, so an infinity goes out as the nearest finite
/// number (`f64::MAX`, `f64::MIN`), which the tool reads the same except in its past-the-end sentence, where it
/// prints the number as JavaScript does (`js_number_string`); for +Infinity, which can be past the end, the pair
/// puts back the `Infinity` the fork prints. Every other offset is sent unchanged with no pair.
pub(super) fn node_wire_offset(offset: Option<f64>) -> (Option<Value>, Option<(String, &'static str)>) {
    match offset {
        None => (None, None),
        Some(offset) if offset.is_nan() => (None, None),
        Some(offset) if offset == f64::INFINITY => (
            Some(Value::from(f64::MAX)),
            Some((
                format!("offset {} is past the end", js_number_string(f64::MAX)),
                "offset Infinity is past the end",
            )),
        ),
        Some(offset) => (Some(Value::from(offset.max(f64::MIN))), None),
    }
}
