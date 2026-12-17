//! `read_impact_args`: the `format` argument of a `impact` or `callers` call.

use serde_json::{Map, Value};
use tool_support_arguments::format_refusal;

/// Whether the call asks for JSON: `format` absent, JSON null or `"text"` is text (`false`), `"json"` is JSON
/// (`true`). Any other string or value is refused with `format_refusal`.
pub fn read_impact_args(args: &Map<String, Value>) -> Result<bool, String> {
    match args.get("format") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::String(format)) if format == "text" => Ok(false),
        Some(Value::String(format)) if format == "json" => Ok(true),
        Some(Value::String(format)) => Err(format_refusal(Some(format))),
        Some(_) => Err(format_refusal(None)),
    }
}
