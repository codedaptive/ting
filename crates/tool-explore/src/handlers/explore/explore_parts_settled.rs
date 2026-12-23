use super::explore_parts::{ExploreRead, Settled};
use crate::explore::session::ExploreEmission;
use ::server_core::protocol::ToolResult;
use ::store::{StateRead, StoreError};
use ::tool_support::handlers::{folder_move, stale_layer_read, tool_failure};
use ::tool_support::project::IndexedProject;

pub(super) fn settled(
    project: &IndexedProject,
    read: Result<(ExploreRead, usize), StoreError>,
) -> Result<(Settled, usize), (ToolResult, Option<ExploreEmission>)> {
    if let Some(guidance) = stale_layer_read(project, false) {
        let moved = match &guidance {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => folder_move(project, states, None),
        };
        return Ok((Settled::Guidance(guidance, moved), 0));
    }
    read.map(|(outcome, waiting)| (Settled::Explore(outcome), waiting))
        .map_err(|error| (tool_failure(&error.to_string()), None))
}
