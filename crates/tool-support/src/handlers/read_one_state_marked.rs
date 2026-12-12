use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::stale_layer_read::stale_layer_read;
use super::tool_failure::tool_failure;
use crate::completeness::stale_files;
use crate::project::IndexedProject;

pub(crate) fn read_one_state_marked(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> (OneStateAnswer, Vec<String>),
) -> Result<(StateRead<OneStateAnswer>, Vec<String>, usize), ToolResult> {
    let outcome = project.read_state(|p| Ok((read(p), p.graph().store().counts()?.pending_references)));
    if let Some(guidance) = stale_layer_read(project, judged) {
        return Ok((guidance, Vec::new(), 0));
    }
    Ok(match outcome.map_err(|error| tool_failure(&error.to_string()))? {
        StateRead::Read { value: ((answer, marked), pending), states } => {
            let stale = match &answer {
                OneStateAnswer::Answer { used, .. } => merged_stale(project, used, marked),
                OneStateAnswer::Failed(_) => Vec::new(),
            };
            (StateRead::Read { value: answer, states }, stale, pending)
        }
        StateRead::Unsettled { states } => (StateRead::Unsettled { states }, Vec::new(), 0),
    })
}

pub(super) fn merged_stale(project: &IndexedProject, used: &[FileRecord], marked: Vec<String>) -> Vec<String> {
    let mut stale = stale_files(project.root(), used);
    for path in marked {
        if !stale.contains(&path) {
            stale.push(path);
        }
    }
    stale
}
