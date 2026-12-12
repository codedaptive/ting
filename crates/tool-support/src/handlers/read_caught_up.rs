use ::server_core::protocol::{FreshSync, ToolResult};
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::read_one_state::read_one_state;
use super::xiu::catch_up;
use crate::project::IndexedProject;

pub fn read_caught_up(
    project: &IndexedProject,
    judged: bool,
    fresh_sync: Option<&dyn FreshSync>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<(StateRead<OneStateAnswer>, Vec<String>, usize), ToolResult> {
    let (outcome, stale, pending) = read_one_state(project, judged, &mut read)?;
    let Some(fresh_sync) = fresh_sync.filter(|_| !stale.is_empty()) else {
        return Ok((outcome, stale, pending));
    };
    catch_up(project, fresh_sync);
    read_one_state(project, judged, &mut read)
}
