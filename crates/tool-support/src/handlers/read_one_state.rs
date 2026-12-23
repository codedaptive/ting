use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::read_one_state_marked::read_one_state_marked;
use crate::project::IndexedProject;

pub(crate) fn read_one_state(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<(StateRead<OneStateAnswer>, Vec<String>, usize), ToolResult> {
    read_one_state_marked(project, judged, |p| (read(p), Vec::new()))
}
