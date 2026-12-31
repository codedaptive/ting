use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::read_one_state_marked::merged_stale;
use super::read_one_state_moved::MovedRead;
use super::stale_layer_read::stale_layer_read;
use super::stale_with_moved::stale_with_moved;
use super::tool_failure::tool_failure;
use super::xiu::folder_revision_moved;
use crate::project::IndexedProject;

pub(crate) fn read_one_state_moved_marked(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> (OneStateAnswer, Vec<String>),
) -> Result<MovedRead, ToolResult> {
    let outcome = project.read_state_counted(|p| Ok(read(p)));
    if let Some(guidance) = stale_layer_read(project, judged) {
        let moved = match &guidance {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => folder_revision_moved(project.root(), states),
        };
        return Ok((guidance, Vec::new(), moved, 0));
    }
    let root = project.root();
    let (outcome, waiting) = outcome.map_err(|error| tool_failure(&error.to_string()))?;
    Ok(match outcome {
        StateRead::Read { value: (answer, marked), states } => {
            let (stale, moved) = match &answer {
                OneStateAnswer::Answer { used, .. } => {
                    let moved = folder_revision_moved(project.root(), &states);
                    let merged = merged_stale(project, used, marked);
                    (stale_with_moved(root, merged, moved.as_ref(), used), moved)
                }
                OneStateAnswer::Failed(_) | OneStateAnswer::StaleLayerGuidance { .. } => (Vec::new(), None),
            };
            (StateRead::Read { value: answer, states }, stale, moved, waiting)
        }
        StateRead::Unsettled { states } => {
            let moved = folder_revision_moved(project.root(), &states);
            (StateRead::Unsettled { states }, Vec::new(), moved, waiting)
        }
    })
}
