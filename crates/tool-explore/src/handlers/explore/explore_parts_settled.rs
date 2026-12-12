use super::explore_parts::{ExploreRead, Settled};
use crate::explore::session::ExploreEmission;
use ::server_core::protocol::ToolResult;
use ::store::{StateRead, StoreError};
use ::tool_support::handlers::{folder_move, stale_layer_read_counted, tool_failure};
use ::tool_support::project::IndexedProject;

pub(super) fn settled(
    project: &IndexedProject,
    read: Result<ExploreRead, StoreError>,
) -> Result<Settled, (ToolResult, Option<ExploreEmission>)> {
    if let Some((guidance, pending)) = stale_layer_read_counted(project, false) {
        let moved = match &guidance {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => folder_move(project, states, None),
        };
        return Ok(Settled::Guidance(guidance, moved, pending));
    }
    read.map(Settled::Explore).map_err(|error| (tool_failure(&error.to_string()), None))
}
