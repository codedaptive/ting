//! Whether a tool result reports a failure.

use serde_json::Value;

/// True when the `tools/call` result `result` has `isError: true` exactly; false or absent is success, as
/// mootx01's botLink decides between exit 0 and 2.
pub fn is_tool_error(result: &Value) -> bool {
    result.get("isError") == Some(&Value::Bool(true))
}
