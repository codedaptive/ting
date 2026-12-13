//! The reason in a server answer that says the index exists but could not be opened.

use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::OPEN_FAILURE_GUIDANCE;

// The line the server appends to an index it cannot open (`call.projects.open` failing in
// crates/tool-support/src/registry/project_tool_answer_call.rs) is tool-support's `OPEN_FAILURE_GUIDANCE`, used
// here rather than copied so the match follows its wording. It is MCP guidance for an agent, not command text: a
// command drops it, with the server's `Error: ` prefix, and prints the open message alone after its own failure
// prefix (the command keeps its output text, server spec rule 39), then exits 1.

/// The prefix the server's `error_result` puts before its message
/// (crates/tool-support/src/handlers/error_result.rs).
const ERROR_PREFIX: &str = "Error: ";

/// The server's open message when `result` is an error whose first text ends with the retry guidance: the text
/// before the guidance, less one leading `Error: ` when present. None for any other answer, which the command
/// prints as it is, `Error: ` included.
pub fn open_failure_reason(result: &ToolResult) -> Option<String> {
    if !result.is_error {
        return None;
    }
    let reason = result.content.first()?.text.strip_suffix(OPEN_FAILURE_GUIDANCE)?;
    Some(reason.strip_prefix(ERROR_PREFIX).unwrap_or(reason).to_string())
}
