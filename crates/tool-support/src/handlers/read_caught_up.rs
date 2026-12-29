use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::read_one_state::read_one_state;
use super::xiu::catch_up;
use crate::checkpoint::BudgetedSync;
use crate::project::IndexedProject;

pub fn read_caught_up(
    project: &IndexedProject,
    judged: bool,
    fresh_sync: Option<BudgetedSync<'_>>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<(StateRead<OneStateAnswer>, Vec<String>, usize), ToolResult> {
    let (outcome, stale, waiting) = read_one_state(project, judged, &mut read)?;
    let Some(fresh_sync) = fresh_sync.filter(|_| !stale.is_empty()) else {
        return Ok((outcome, stale, waiting));
    };
    catch_up(project, fresh_sync);
    read_one_state(project, judged, &mut read)
}
