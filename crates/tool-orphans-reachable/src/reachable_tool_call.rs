//! `Tool` methods: shared admission, then `answer_reachable` on the project it opened.
//!
//! No sibling test: it only hands the opened project to `handle_reachable` or `answer_reachable`, and the integration
//! test calls `answer_reachable` directly.

use super::{answer_reachable, handle_reachable, ReachableTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for ReachableTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, handle_reachable)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.project.call_with_session_answer(call, session, |project, args, _| {
            answer_reachable(project, args, session.fresh_sync)
        })
    }
}
