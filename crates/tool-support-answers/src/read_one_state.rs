//! `read_one_state`: a tool's read in one state of the index, with the used files that differ on disk.
//! No sibling test: it reads a real store. The integration tests of crates/tessera/tests/tools/tool_index_state_all.rs
//! and `zit_stale_pin_answers_guidance` (crates/tessera/tests/tools/tool_support_open_indexed_project_over.rs) prove it.

use server_core::projects::ProjectHandle;
use server_core::protocol::ToolResult;
use store::StateRead;

use crate::one_state_answer::OneStateAnswer;
use crate::stale_layer_read::stale_layer_read;
use tool_support_arguments::tool_failure::tool_failure;
use tool_support_project::IndexedProject;
use tool_support_state::stale_files;

/// Runs `read` in one state of `project`'s index (`IndexedProject::read_state`; SPEC-codegraph-server rule 54) and
/// gives its outcome with the used files of a finished answer that differ on disk (`stale_files`), tested after the
/// read; any other outcome has none. When an overlay layer is not caught up over its base's new revision
/// (`stale_layer_read`, asked after the read whatever it gave, a store error included), the outcome
/// is `stale_layer_answer`'s guidance with the stack's states, completeness only when `judged`, and no stale files:
/// never an answer from the layer as it stands or from the base alone (rule 11). Otherwise a store error the read
/// met on its settled try is a `tool_failure`.
pub fn read_one_state(
    project: &IndexedProject,
    judged: bool,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<(StateRead<OneStateAnswer>, Vec<String>), ToolResult> {
    let outcome = project.read_state(|p| Ok(read(p)));
    if let Some(guidance) = stale_layer_read(project, judged) {
        return Ok((guidance, Vec::new()));
    }
    let outcome = outcome.map_err(|error| tool_failure(&error.to_string()))?;
    let stale = match &outcome {
        StateRead::Read { value: OneStateAnswer::Answer { used, .. }, .. } => stale_files(project.root(), used),
        _ => Vec::new(),
    };
    Ok((outcome, stale))
}
