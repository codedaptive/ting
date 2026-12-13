//! `one_state_json`: a tool's JSON answer from its one-state read, ending with the state it was read from.

use server_core::protocol::ToolResult;
use store::StateRead;

use crate::one_state_answer::OneStateAnswer;
use crate::one_state_json_with_folder::one_state_json_with_folder;

/// The JSON answer of a one-state read for an answer that names no folder revision (SPEC-codegraph-server rules 45,
/// 53, 54 and 56): `one_state_json_with_folder` with no move, so the object ends with `completeness` (when it has
/// one), `indexState` and `staleFiles` (when `stale` names any file).
pub fn one_state_json(outcome: StateRead<OneStateAnswer>, stale: &[String]) -> ToolResult {
    one_state_json_with_folder(outcome, stale, None)
}
