use ::server_core::protocol::ToolResult;

use super::one_state_answer::OneStateAnswer;
use super::read_one_state_moved::{read_one_state_moved, MovedRead};
use super::xiu::catch_up;
use crate::checkpoint::BudgetedSync;
use crate::project::IndexedProject;

pub fn read_moved_caught_up(
    project: &IndexedProject,
    judged: bool,
    fresh_sync: Option<BudgetedSync<'_>>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<MovedRead, ToolResult> {
    let first = read_one_state_moved(project, judged, &mut read)?;
    let Some(fresh_sync) = fresh_sync.filter(|_| !first.1.is_empty() || first.2.is_some()) else {
        return Ok(first);
    };
    catch_up(project, fresh_sync);
    read_one_state_moved(project, judged, &mut read)
}
