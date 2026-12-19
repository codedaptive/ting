use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use serde_json::Value;

use super::marked_answer::marked_answer;
use super::one_state_json_with_folder::one_state_json_with_folder;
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
        Ok((outcome, stale)) => {
            let waiting = project.waiting_for_read(&outcome);
            one_state_json_with_folder(outcome, &stale, None, waiting)
        }
        Err(failure) => failure,
    }
}
