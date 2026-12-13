//! `read_one_state_moved`: a tool's read in one state of the index, with the used files that differ on disk or since
//! the recorded revision, and the move of the folder's revision.
//! No sibling test: it reads a real store and runs the real `Vcs`. The integration tests
//! `crates/tessera/tests/tools/tool_source_branch_switch.rs` prove it through symbol and node.

use server_core::projects::ProjectHandle;
use server_core::protocol::ToolResult;
use store::StateRead;

use crate::folder_move::folder_move;
use crate::one_state_answer::OneStateAnswer;
use crate::stale_layer_read::stale_layer_read;
use crate::stale_with_moved::stale_with_moved;
use tool_support_arguments::tool_failure::tool_failure;
use tool_support_project::IndexedProject;
use tool_support_revision::RevisionMove;
use tool_support_state::stale_files;

/// What `read_one_state_moved` gives: the read's outcome, its stale files and the folder's revision move.
pub type MovedRead = (StateRead<OneStateAnswer>, Vec<String>, Option<RevisionMove>);

/// `read_one_state`'s read (SPEC-codegraph-server rules 11, 53 and 54: `stale_layer_read`'s guidance, with
/// completeness only when `judged`, then a store error as a `tool_failure`) that also reads the index's copied-in
/// mark (`Store::copied_in`) in the same state. Every outcome but a failure gives the folder's revision move
/// (`folder_move`, none while the mark is set, rule 55): a settled answer from the states read and the mark read with
/// them; the guidance and an unsettled read from the states they carry, the mark read on its own. A settled answer's
/// stale files are the used files that differ on disk or are gone from it (`stale_files`), then, when the revision
/// moved, the used files that differ since the recorded revision (`stale_with_moved`); any other outcome has none.
pub(crate) fn read_one_state_moved(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<MovedRead, ToolResult> {
    let outcome = project.read_state(|p| {
        let copied_in = p.graph().store().copied_in()?;
        Ok((read(p), copied_in))
    });
    if let Some(guidance) = stale_layer_read(project, judged) {
        let moved = match &guidance {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => folder_move(project, states, None),
        };
        return Ok((guidance, Vec::new(), moved));
    }
    let root = project.root();
    Ok(match outcome.map_err(|error| tool_failure(&error.to_string()))? {
        StateRead::Read { value: (answer, copied_in), states } => {
            let (stale, moved) = match &answer {
                OneStateAnswer::Answer { used, .. } => {
                    let moved = folder_move(project, &states, Some(copied_in));
                    (stale_with_moved(root, stale_files(root, used), moved.as_ref(), used), moved)
                }
                OneStateAnswer::Failed(_) => (Vec::new(), None),
            };
            (StateRead::Read { value: answer, states }, stale, moved)
        }
        StateRead::Unsettled { states } => {
            let moved = folder_move(project, &states, None);
            (StateRead::Unsettled { states }, Vec::new(), moved)
        }
    })
}
