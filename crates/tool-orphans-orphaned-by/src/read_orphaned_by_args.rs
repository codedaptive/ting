//! `read_orphaned_by_args`: the symbol arguments of one `orphaned_by` call.

use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::error_result;
use serde_json::{Map, Value};

const SYMBOLS_REFUSED: &str = "symbols must be a non-empty array of strings";

/// The `symbols` strings, in order. A missing, empty or non-array `symbols`, or an entry that is not a string, is an
/// error. A `format` other than `json` is guidance, with no index state since nothing was read.
pub(super) fn read_orphaned_by_args(args: &Map<String, Value>) -> Result<Vec<String>, ToolResult> {
    let symbols = args
        .get("symbols")
        .and_then(Value::as_array)
        .filter(|symbols| !symbols.is_empty())
        .ok_or_else(|| error_result(SYMBOLS_REFUSED))?;
    let symbols: Vec<String> = symbols
        .iter()
        .map(|symbol| symbol.as_str().map(str::to_string).ok_or_else(|| error_result(SYMBOLS_REFUSED)))
        .collect::<Result<_, _>>()?;
    match args.get("format") {
        None => Ok(symbols),
        Some(Value::String(format)) if format == "json" => Ok(symbols),
        Some(Value::String(format)) => Err(ToolResult::text(format!("✗ format must be json, got \"{format}\""))),
        Some(_) => Err(ToolResult::text("✗ format must be json.".to_string())),
    }
}
