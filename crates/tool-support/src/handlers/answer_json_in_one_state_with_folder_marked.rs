use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use serde_json::Value;

use super::marked_answer::marked_answer;
use super::one_state_json_with_folder::one_state_json_with_folder;
use super::read_one_state_moved_marked::read_one_state_moved_marked;
use crate::project::IndexedProject;

pub fn answer_json_in_one_state_with_folder_marked(
    project: &IndexedProject,
    mut read: impl FnMut(&IndexedProject) -> (Value, Vec<FileRecord>),
) -> ToolResult {
    match read_one_state_moved_marked(project, false, |p| {
        let (value, used) = read(p);
        marked_answer(p, &value, used)
    }) {
        Ok((outcome, stale, moved)) => {
            let waiting = project.waiting_for_read(&outcome);
            one_state_json_with_folder(outcome, &stale, moved.as_ref(), waiting)
        }
        Err(failure) => failure,
    }
}
