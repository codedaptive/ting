//! `read_one_state`: a tool's read in one state of the index, with the used files that differ on disk.

use tool_protocol::ProjectHandle;
use tool_protocol::ToolResult;
use store::StateRead;

use crate::one_state_answer::OneStateAnswer;
use crate::stale_layer_read::stale_layer_read;
use tool_support_arguments::tool_failure::tool_failure;
use tool_support_state::stale_files;

/// Runs `read` in one state of `project`'s index (`ProjectHandle::read_state`; SPEC-codegraph-server rule 54) and
/// gives its outcome with the used files of a finished answer that differ on disk (`stale_files`), tested after the
/// read; any other outcome has none. When an overlay layer is not caught up over its base's new revision
/// (`stale_layer_read`, asked after the read whatever it gave, a store error included), the outcome
/// is `stale_layer_answer`'s guidance with the stack's states, completeness only when `judged`, and no stale files:
/// never an answer from the layer as it stands or from the base alone (rule 11). Otherwise a store error the read
/// met on its settled try is a `tool_failure`.
pub fn read_one_state(
    project: &dyn ProjectHandle,
    judged: bool,
    mut read: impl FnMut(&dyn ProjectHandle) -> OneStateAnswer,
) -> Result<(StateRead<OneStateAnswer>, Vec<String>), ToolResult> {
    let outcome = project.read_state(|p| Ok(read(p)));
    if let Some(guidance) = stale_layer_read(project, judged) {
        return Ok((guidance, Vec::new()));
    }
    let outcome = outcome.map_err(index_failure)?;
    let stale = match &outcome {
        StateRead::Read { value: OneStateAnswer::Answer { used, .. }, .. } => stale_files(project.root(), used),
        _ => Vec::new(),
    };
    Ok((outcome, stale))
}

/// Keep the index diagnostic that tool callers received before reads crossed the graph interface.
pub(crate) fn index_failure(error: graph_api::GraphError) -> ToolResult {
    tool_failure(&store::StoreError::from(error).to_string())
}
