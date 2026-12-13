//! `read_caught_up`: a tool's read in one state of the index, caught up once first when the read used a stale file.

use ::server_core::protocol::{FreshSync, ToolResult};
use ::store::StateRead;

use crate::one_state_answer::OneStateAnswer;
use crate::read_one_state::read_one_state;
use tool_support_project::IndexedProject;
use tool_support_revision::catch_up;

/// Reads `read` in one state of `project`'s index with its stale used files (`read_one_state`, SPEC-codegraph-server
/// rule 54). When that read settled with a used file that differs on disk and `fresh_sync` is lent, the root is caught
/// up once (`catch_up`, rule 55) and `read` runs once more; that second read is given with its own stale files, so a
/// file the catch-up did not bring level is still listed stale. Otherwise the first read is given, with no sync. A
/// layer not caught up over its base's new revision answers `read_one_state`'s guidance, its completeness only when
/// `judged`; a store error is the `tool_failure` `read_one_state` gives.
pub fn read_caught_up(
    project: &IndexedProject,
    judged: bool,
    fresh_sync: Option<&dyn FreshSync>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<(StateRead<OneStateAnswer>, Vec<String>), ToolResult> {
    let (outcome, stale) = read_one_state(project, judged, &mut read)?;
    let Some(fresh_sync) = fresh_sync.filter(|_| !stale.is_empty()) else {
        return Ok((outcome, stale));
    };
    catch_up(project, fresh_sync);
    read_one_state(project, judged, &mut read)
}
