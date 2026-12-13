//! The handler-only argument used to carry trusted session focus through plain handlers.

/// Never accepted from tool arguments: `ProjectTool::call` overwrites it from `ToolCall.focus`, even when empty.
pub const SESSION_FOCUS_ARG: &str = "__cgSessionFocus";
