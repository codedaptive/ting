//! `measure_pending_with`: the pending count of an open project, over a supplied measurement.

use std::path::Path;

use repo_state_freshness::PendingChangeCounts;
use server_core::projects::ProjectHandle;
use source_files::ScanConfig;
use store::{IndexCompletion, Store, StoreError};

use tool_support_project::IndexedProject;

/// The fork counts `getChangedFiles` (fork 4fdda779 checkpoint.ts:232-239): added + modified + removed. `measure`
/// gets the open project's root and store with the scan settings of the project's `ccting.json` (the ones the
/// sync loads), so call arguments cannot redirect it; an error is `None`, printed `pending=unknown`.
///
/// Only an index whose completion reads `IndexCompletion::Complete` is measured. One whose last job was cut short
/// (`Incomplete`), one with neither a write count nor an incomplete mark (`Unrecorded`, which is not read as
/// complete), and one whose completion read is an error (as for a layered store with a stale pin) answer `None`
/// without calling `measure` (server spec rule 56).
pub(super) fn measure_pending_with(
    project: &IndexedProject,
    measure: impl FnOnce(&Path, &Store, &ScanConfig) -> Result<PendingChangeCounts, StoreError>,
) -> Option<usize> {
    let store = project.graph().store();
    if !matches!(store.completion(), Ok(IndexCompletion::Complete)) {
        return None;
    }
    let root = ProjectHandle::root(project);
    measure(root, store, &::source_files::load_scan_config(root))
        .ok()
        .map(|counts| counts.added + counts.modified + counts.removed)
}
