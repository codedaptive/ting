//! `error_result`: an answer flagged as an error.

use ::server_core::protocol::ToolResult;

/// The fork's `errorResult`: one text item, "Error: " and the message, with `isError` set. For a refused argument
/// or a real malfunction only; an expected condition (no index, a path outside the session) is answered as text,
/// since an error teaches the agent to abandon the tools.
pub fn error_result(message: &str) -> ToolResult {
    let mut result = ToolResult::text(format!("Error: {message}"));
    result.is_error = true;
    result
}
