use std::path::Path;

use serde_json::{Map, Value};

use ::repo_state::ChangesSinceIndexOptions;
use ::repo_state::PendingChangeCounts;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::store::Store;
use ::store::StoreError;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::project::IndexedProject;

use super::handle_status_result::handle_status_result;
use super::read_status_facts_with_measure::read_status_facts_with_measure;
use super::StatusLineage;

pub fn handle_status_with_measure(
    project: &IndexedProject,
    _args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    lineage: StatusLineage,
    mut measure: impl FnMut(
        &Path,
        &Store,
        &ChangesSinceIndexOptions<'_>,
    ) -> Result<Option<PendingChangeCounts>, StoreError>,
) -> ToolResult {
    answer_in_one_state(project, |p| {
        handle_status_result(read_status_facts_with_measure(p, &lineage, &mut measure), mismatch)
    })
}
