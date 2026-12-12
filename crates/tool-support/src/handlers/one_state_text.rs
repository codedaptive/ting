use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::one_state_text_with_folder::one_state_text_with_folder;

pub fn one_state_text(outcome: StateRead<OneStateAnswer>, stale: &[String]) -> ToolResult {
    one_state_text_with_folder(outcome, stale, None, None)
}
