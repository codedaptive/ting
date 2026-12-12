use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::read_state_counted::read_state_counted;
use super::stale_layer_read_counted::stale_layer_read_counted;
use super::tool_failure::tool_failure;
use crate::completeness::stale_files;
use crate::project::IndexedProject;

pub(crate) fn read_one_state_marked(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> (OneStateAnswer, Vec<String>),
) -> Result<(StateRead<OneStateAnswer>, Vec<String>, usize), ToolResult> {
    let outcome = read_state_counted(project, |p| Ok(read(p)));
    if let Some((guidance, pending)) = stale_layer_read_counted(project, judged) {
        return Ok((guidance, Vec::new(), pending));
    }
    let (outcome, pending) = outcome.map_err(|error| tool_failure(&error.to_string()))?;
    Ok(match outcome {
        StateRead::Read { value: (answer, marked), states } => {
            let stale = match &answer {
                OneStateAnswer::Answer { used, .. } => merged_stale(project, used, marked),
                OneStateAnswer::Failed(_) => Vec::new(),
            };
            (StateRead::Read { value: answer, states }, stale, pending)
        }
        StateRead::Unsettled { states } => (StateRead::Unsettled { states }, Vec::new(), pending),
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
