//! `orphans_answer`: the server's `orphans` answer as `<program> orphans` writes it
//! (fork orphans/extension.ts:58-60).

use ::server_core::protocol::ToolResult;

/// The start of `tool_failure`'s text (crates/tool-support/src/handlers/tool_failure.rs), which the tool answers
/// a failed store read with.
const FAILURE_HEAD: &str = "Error: Tool execution failed: ";

/// The end of `tool_failure`'s text: MCP guidance for an agent, not command text, so the CLI drops it.
const FAILURE_TAIL: &str = ". This is an internal Ting error — retry the call once; if it persists, continue \
without Ting for this task.";

/// `result` as it is, except a failed store read (an error whose text is `tool_failure`'s): that is the success-shaped
/// `✗ <message>` the fork's CLI prints for it, which `write_tool_form_result` writes on `err` with exit 1.
pub(crate) fn orphans_answer(result: ToolResult) -> ToolResult {
    let message = result.content.first().filter(|_| result.is_error).and_then(|first| {
        first.text.strip_prefix(FAILURE_HEAD).and_then(|text| text.strip_suffix(FAILURE_TAIL))
    });
    match message {
        Some(message) => ToolResult::text(format!("✗ {message}")),
        None => result,
    }
}
