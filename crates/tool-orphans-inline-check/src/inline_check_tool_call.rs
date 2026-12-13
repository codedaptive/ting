//! `Tool` methods: shared admission, then `answer_inline_check` on the project it opened.
//!
//! No sibling test: it only hands the opened project to `handle_inline_check` or `answer_inline_check`.
//! `zit_inline_check_expression` and `zit_inline_check_let` (crates/tessera/tests/server/xiu_part_c.rs) call `call`
//! through the tool registry.

use super::{answer_inline_check, handle_inline_check, inline_check_tool::InlineCheckTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for InlineCheckTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, handle_inline_check)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.project.call_with_session_answer(call, session, |project, args, _| {
            answer_inline_check(project, args, session.fresh_sync)
        })
    }
}
