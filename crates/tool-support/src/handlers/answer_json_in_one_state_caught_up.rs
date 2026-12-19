use ::server_core::protocol::{FreshSync, ToolResult};

use super::one_state_answer::OneStateAnswer;
use super::one_state_json_with_folder::one_state_json_with_folder;
use super::read_caught_up::read_caught_up;
use crate::project::IndexedProject;

pub fn answer_json_in_one_state_caught_up(
    project: &IndexedProject,
    fresh_sync: Option<&dyn FreshSync>,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_caught_up(project, true, fresh_sync, read) {
        Ok((outcome, stale)) => {
            let waiting = project.waiting_for_read(&outcome);
            one_state_json_with_folder(outcome, &stale, None, waiting)
        }
        Err(failure) => failure,
    }
}
