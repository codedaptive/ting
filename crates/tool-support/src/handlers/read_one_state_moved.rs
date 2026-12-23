use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::xiu::RevisionMove;
use super::read_one_state_moved_marked::read_one_state_moved_marked;
use crate::project::IndexedProject;

pub type MovedRead = (StateRead<OneStateAnswer>, Vec<String>, Option<RevisionMove>, usize);

pub(crate) fn read_one_state_moved(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<MovedRead, ToolResult> {
    read_one_state_moved_marked(project, judged, |p| (read(p), Vec::new()))
}
