use std::cell::RefCell;

use ::server_core::protocol::ToolResult;

use super::printed_files::printed_files;
use super::settled_files::settled_files;
use crate::handlers::{one_state_json_with_folder, one_state_text_with_folder, read_one_state, OneStateAnswer};
use crate::project::IndexedProject;
use crate::text::truncate_output;

pub fn answer_noting_in_one_state(
    project: &IndexedProject,
    judged: bool,
    json: bool,
    files: &RefCell<Vec<String>>,
    mut read: impl FnMut(&IndexedProject, &mut Vec<String>) -> OneStateAnswer,
) -> ToolResult {
    let mut noted = Vec::new();
    let outcome = read_one_state(project, judged, |p| {
        noted.clear();
        read(p, &mut noted)
    });
    let (outcome, stale) = match outcome {
        Ok(read) => read,
        Err(failure) => {
            files.replace(Vec::new());
            return failure;
        }
    };
    files.replace(settled_files(project, &outcome, |body, _| {
        if json {
            noted
        } else {
            printed_files(&truncate_output(body), &noted)
        }
    }));
    let waiting = project.waiting_for_read(&outcome);
    if json {
        one_state_json_with_folder(outcome, &stale, None, waiting)
    } else {
        one_state_text_with_folder(outcome, &stale, None, waiting)
    }
}
