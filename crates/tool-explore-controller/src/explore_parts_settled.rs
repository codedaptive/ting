//! `settled`: the read `explore_parts` answers from, or the catch-up guidance of an index layer not caught up.
//! No sibling test: it reads a real store; explore_parts_tests.rs proves it through explore_parts.

use crate::explore_parts::{ExploreRead, Settled};
use ::store::{StateRead, StoreError};
use server_core::protocol::ToolResult;
use tool_explore_session::ExploreEmission;
use tool_support_answers::{folder_move, stale_layer_read};
use tool_support_arguments::tool_failure;
use tool_support_project::IndexedProject;

/// A read of `explore_parts` to answer from: the catch-up guidance with the folder's revision move (`folder_move`)
/// when an index layer is not caught up over its base's new revision (`stale_layer_read`, asked whatever the read
/// gave), else explore's own read; or the call's whole answer, the `tool_failure` of a store error.
pub(super) fn settled(
    project: &IndexedProject,
    read: Result<ExploreRead, StoreError>,
) -> Result<Settled, (ToolResult, Option<ExploreEmission>)> {
    if let Some(guidance) = stale_layer_read(project, false) {
        let moved = match &guidance {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => folder_move(project, states, None),
        };
        return Ok(Settled::Guidance(guidance, moved));
    }
    read.map(Settled::Explore).map_err(|error| (tool_failure(&error.to_string()), None))
}
