use super::build_explore_with_capabilities::build_explore_with_capabilities;
use super::explore_parts::ExploreRead;
use crate::explore::session::ExploreProjectState;
use ::server_core::projects::ProjectHandle;
use ::store::{StateRead, StoreError};
use ::tool_support::completeness::{stale_files_with, used_records};
use ::tool_support::handlers::xiu::folder_revision_moved;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

pub(super) fn read_explore(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
) -> Result<(ExploreRead, usize), StoreError> {
    let (outcome, waiting) = project.read_state_counted(|p| {
        Ok(build_explore_with_capabilities(p, query, args, prior, node_listed).map(|answer| {
            let used = used_records(p, answer.section_paths.iter().map(String::as_str));
            (answer, used)
        }))
    })?;
    let (stale, moved) = match &outcome {
        StateRead::Read { value: Ok((_, used)), states } => {
            (stale_files_with(project.file_source(), project.root(), used), folder_revision_moved(project.root(), states))
        }
        StateRead::Read { value: Err(_), .. } => (Vec::new(), None),
        StateRead::Unsettled { states } => (Vec::new(), folder_revision_moved(project.root(), states)),
    };
    Ok(((outcome, stale, moved), waiting))
}
