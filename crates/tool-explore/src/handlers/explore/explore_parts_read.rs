use super::build_explore_with_capabilities::build_explore_with_capabilities;
use super::explore_parts::ExploreRead;
use crate::explore::session::ExploreProjectState;
use ::server_core::projects::ProjectHandle;
use ::store::{StateRead, StoreError};
use ::tool_support::completeness::{stale_files, used_records};
use ::tool_support::handlers::folder_move;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

pub(super) fn read_explore(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
) -> Result<ExploreRead, StoreError> {
    let outcome = project.read_state(|p| {
        let copied_in = p.graph().store().copied_in()?;
        let pending = p.graph().store().counts()?.pending_references;
        Ok(build_explore_with_capabilities(p, query, args, prior, node_listed).map(|answer| {
            let used = used_records(p, answer.section_paths.iter().map(String::as_str));
            (answer, used, copied_in, pending)
        }))
    })?;
    let (stale, moved) = match &outcome {
        StateRead::Read { value: Ok((_, used, copied_in, _)), states } => {
            (stale_files(project.root(), used), folder_move(project, states, Some(*copied_in)))
        }
        StateRead::Read { value: Err(_), .. } => (Vec::new(), None),
        StateRead::Unsettled { states } => (Vec::new(), folder_move(project, states, None)),
    };
    Ok((outcome, stale, moved))
}
