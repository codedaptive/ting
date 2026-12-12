use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use serde_json::Value;

use super::marked_answer::marked_answer;
use super::one_state_json::one_state_json;
use super::read_one_state_marked::read_one_state_marked;
use crate::project::IndexedProject;

pub fn answer_json_in_one_state_marked(
    project: &IndexedProject,
    mut read: impl FnMut(&IndexedProject) -> (Value, Vec<FileRecord>),
) -> ToolResult {
    match read_one_state_marked(project, false, |p| {
        let (value, used) = read(p);
        marked_answer(p, &value, used)
    }) {
        Ok((outcome, stale)) => one_state_json(outcome, &stale),
        Err(failure) => failure,
    }
}
