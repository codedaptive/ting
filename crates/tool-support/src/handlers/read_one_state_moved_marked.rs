use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::folder_move::folder_move;
use super::one_state_answer::OneStateAnswer;
use super::read_one_state_marked::merged_stale;
use super::read_one_state_moved::MovedRead;
use super::read_state_counted::read_state_counted;
use super::stale_layer_read_counted::stale_layer_read_counted;
use super::stale_with_moved::stale_with_moved;
use super::tool_failure::tool_failure;
use crate::project::IndexedProject;

pub(crate) fn read_one_state_moved_marked(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> (OneStateAnswer, Vec<String>),
) -> Result<MovedRead, ToolResult> {
    let outcome = read_state_counted(project, |p| {
        let copied_in = p.graph().store().copied_in()?;
        Ok((read(p), copied_in))
    });
    if let Some((guidance, pending)) = stale_layer_read_counted(project, judged) {
        let moved = match &guidance {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => folder_move(project, states, None),
        };
        return Ok((guidance, Vec::new(), moved, pending));
    }
    let root = project.root();
    let (outcome, pending) = outcome.map_err(|error| tool_failure(&error.to_string()))?;
    Ok(match outcome {
        StateRead::Read { value: ((answer, marked), copied_in), states } => {
            let (stale, moved) = match &answer {
                OneStateAnswer::Answer { used, .. } => {
                    let moved = folder_move(project, &states, Some(copied_in));
                    let merged = merged_stale(project, used, marked);
                    (stale_with_moved(root, merged, moved.as_ref(), used), moved)
                }
                OneStateAnswer::Failed(_) => (Vec::new(), None),
            };
            (StateRead::Read { value: answer, states }, stale, moved, pending)
        }
        StateRead::Unsettled { states } => {
            let moved = folder_move(project, &states, None);
            (StateRead::Unsettled { states }, Vec::new(), moved, pending)
        }
    })
}
