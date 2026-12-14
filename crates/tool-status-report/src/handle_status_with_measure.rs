//! `handle_status_with_measure`: answer status with a supplied changes measurement.

use tool_protocol::ProjectHandle;
use std::path::Path;

use serde_json::{Map, Value};

use repo_state_freshness::ChangesSinceIndexOptions;
use repo_state_freshness::PendingChangeCounts;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_protocol::ToolResult;
use graph_api::ProjectGraph;
use ::store::StoreError;
use ::tool_support::handlers::answer_in_one_state;

use super::handle_status_result::handle_status_result;
use tool_status_facts::read_status_facts_with_measure;

/// Answer as `handle_status` does (the same one-state read, rendering, `Index:` lines and store-error path) with a
/// supplied measurement, so unit tests can avoid the shared measurement worker. The one-state read may retry, so
/// `measure` may be called once per try. Arguments are unread, as in `handle_status`.
pub fn handle_status_with_measure(
    project: &dyn ProjectHandle,
    _args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    mut measure: impl FnMut(
        &Path,
        &dyn ProjectGraph,
        &ChangesSinceIndexOptions<'_>,
    ) -> Result<Option<PendingChangeCounts>, StoreError>,
) -> ToolResult {
    answer_in_one_state(project, |p| {
        handle_status_result(read_status_facts_with_measure(p, &mut measure), mismatch)
    })
}
