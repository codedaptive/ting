//! `read_node_args`: read `node`'s arguments as the fork does.

use serde_json::{Map, Value};

use super::js_whole_number::js_whole_number;
use super::node_args::NodeArgs;

/// The arguments of one call with the fork's `typeof` tests: text arguments only when they are strings, numbers
/// only when they are JSON numbers above 0 (`offset` floored and kept as a JavaScript number by `js_whole_number`,
/// `limit` floored to a `usize`, saturating, `line` as given), and the two flags only when exactly `true`.
pub fn read_node_args(args: &Map<String, Value>) -> NodeArgs {
    let text = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
    };
    let positive = |key: &str| args.get(key).and_then(Value::as_f64).filter(|n| *n > 0.0);
    let flag = |key: &str| args.get(key) == Some(&Value::Bool(true));
    NodeArgs {
        symbol: text("symbol").to_string(),
        file: Some(text("file"))
            .filter(|f| !f.is_empty())
            .map(str::to_string),
        line: positive("line"),
        offset: js_whole_number(args.get("offset").and_then(Value::as_f64)),
        limit: positive("limit").map(|n| n.floor() as usize),
        include_code: flag("includeCode"),
        symbols_only: flag("symbolsOnly"),
    }
}
