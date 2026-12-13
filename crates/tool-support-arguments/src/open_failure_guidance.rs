//! The guidance appended to an error answer when the server cannot open a project's index.

/// Appended after the open-failure message by tool-support `registry/project_tool_answer_call.rs` and tool-grep
/// `handlers/grep/grep_tool_call.rs`. The value starts with the newline that separates it from that message.
pub const OPEN_FAILURE_GUIDANCE: &str = "\nRetry the call once; if it persists, continue without Ting for this task and pass the message above on to the user.";
