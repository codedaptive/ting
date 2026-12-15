//! `XiuForm`: what one Xiu command needs to run, as data.

use serde_json::{Map, Value};

/// One Xiu command: its word, the tool it asks, its operands' names in order for the missing-argument refusal,
/// whether the last operand takes any number of values (else it takes exactly `operands.len()`), the tool's
/// arguments built from the operands, and the text form of the tool's JSON answer.
pub(crate) struct XiuForm {
    pub command: &'static str,
    pub tool: &'static str,
    pub operands: &'static [&'static str],
    pub variadic: bool,
    pub tool_args: fn(&[String]) -> Map<String, Value>,
    pub render: fn(&Value) -> String,
}

/// `{"symbol": <the operand as typed>}`.
pub(super) fn symbol_args(operands: &[String]) -> Map<String, Value> {
    Map::from_iter([("symbol".to_string(), Value::from(operands.first().cloned()))])
}

/// `{"file": <the operand as typed>}`.
pub(super) fn file_args(operands: &[String]) -> Map<String, Value> {
    Map::from_iter([("file".to_string(), Value::from(operands.first().cloned()))])
}
