//! `one_state_text`: a tool's text answer from its one-state read, ending with the state it was read from.

use server_core::protocol::ToolResult;
use store::StateRead;

use crate::one_state_answer::OneStateAnswer;
use crate::one_state_text_with_folder::one_state_text_with_folder;

/// The text answer of a one-state read with no `Folder:` line: `one_state_text_with_folder` with no revision move,
/// so an `Answer` ends with its completeness line (when it has one), its `Stale:` lines and its `Index:` lines, and a
/// `Failed` or `Unsettled` read answers as that function says.
pub fn one_state_text(outcome: StateRead<OneStateAnswer>, stale: &[String]) -> ToolResult {
    one_state_text_with_folder(outcome, stale, None)
}
