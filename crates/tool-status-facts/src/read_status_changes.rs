//! `read_status_changes`: measure the working tree against an open project's index.

use std::path::Path;

use ::server_core::projects::ProjectHandle;
use ::source_files::load_scan_config;
use ::store::Store;
use ::store::StoreError;
use repo_state_freshness::ChangesSinceIndexOptions;
use repo_state_freshness::PendingChangeCounts;
use ::tool_support::project::IndexedProject;

use super::change_counts::ChangeCounts;

/// Use the open project's root and reader so call arguments cannot redirect the measurement. The scan is the
/// project's ccting.json, read for each measurement; the bound and clock stay
/// `::repo_state::changes_since_index`'s defaults. `measure` is called once per call. No answer or an error means
/// unknown changes, not a failed status.
pub(super) fn read_status_changes(
    project: &IndexedProject,
    mut measure: impl FnMut(
        &Path,
        &Store,
        &ChangesSinceIndexOptions<'_>,
    ) -> Result<Option<PendingChangeCounts>, StoreError>,
) -> Option<ChangeCounts> {
    let root = ProjectHandle::root(project);
    match measure(
        root,
        project.graph().store(),
        &ChangesSinceIndexOptions {
            scan: load_scan_config(root),
            ..ChangesSinceIndexOptions::default()
        },
    ) {
        Ok(Some(counts)) => Some(ChangeCounts {
            added: counts.added,
            modified: counts.modified,
            removed: counts.removed,
        }),
        Ok(None) | Err(_) => None,
    }
}
