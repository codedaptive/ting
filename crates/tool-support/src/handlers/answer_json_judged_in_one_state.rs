use ::server_core::protocol::ToolResult;

use super::one_state_answer::OneStateAnswer;
use super::one_state_json_with_folder::one_state_json_with_folder;
use super::read_one_state::read_one_state;
use crate::project::IndexedProject;

pub fn answer_json_judged_in_one_state(
    project: &IndexedProject,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_one_state(project, true, read) {
        Ok((outcome, stale)) => {
            let waiting = project.waiting_for_read(&outcome);
            one_state_json_with_folder(outcome, &stale, None, waiting)
        }
        Err(failure) => failure,
    }
}
