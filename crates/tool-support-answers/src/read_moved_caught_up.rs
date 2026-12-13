//! `read_moved_caught_up`: a tool's read in one state of the index, caught up once first when the read used a stale
//! file or the folder's revision moved.
//! No sibling test: it reads a real store and runs the real `Vcs`. The node rows of
//! `crates/tessera/tests/tools/tool_source_branch_switch.rs` prove it.

use ::server_core::protocol::{FreshSync, ToolResult};

use crate::one_state_answer::OneStateAnswer;
use crate::read_one_state_moved::{read_one_state_moved, MovedRead};
use tool_support_project::IndexedProject;
use tool_support_revision::catch_up;

/// Reads `read` in one state of `project`'s index with its stale files and the folder's revision move
/// (`read_one_state_moved`, SPEC-codegraph-server rules 54 and 55). When that read has a stale file or a moved
/// revision and `fresh_sync` is lent, the root is caught up once (`catch_up`) and `read` runs once more; that second
/// read is given with its own stale files and move, so a file or revision the catch-up did not bring level is still
/// answered as such. A moved revision counts whatever the read gave: a settled answer, an unsettled read (the sync
/// lets a read settle, at the folder's revision), or the guidance of a layer not caught up over its base's new
/// revision (`stale_layer_answer`'s, its completeness only when `judged`), since a sync of a layer root rebuilds a
/// stale layer over its base and records the folder's revision. Otherwise the first read is given, with no sync. A
/// store error is a `tool_failure`.
pub fn read_moved_caught_up(
    project: &IndexedProject,
    judged: bool,
    fresh_sync: Option<&dyn FreshSync>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<MovedRead, ToolResult> {
    let first = read_one_state_moved(project, judged, &mut read)?;
    let Some(fresh_sync) = fresh_sync.filter(|_| !first.1.is_empty() || first.2.is_some()) else {
        return Ok(first);
    };
    catch_up(project, fresh_sync);
    read_one_state_moved(project, judged, &mut read)
}
