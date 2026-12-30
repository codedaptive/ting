use super::skips_change_count::skips_change_count;
use ::repo_state::{PendingChangeCounts, PendingChangeReport, Vcs};
use ::server_core::protocol::FreshSync;
use ::store::StoreError;
use std::path::Path;

pub(super) fn count_changes_part(
    sync: Option<&dyn FreshSync>,
    index_root: &Path,
    vcs: &dyn Vcs,
    root: &Path,
    recorded: Option<&str>,
    settled: impl FnOnce() -> Result<bool, StoreError>,
    sparse_reads: impl FnOnce() -> bool,
    count: impl FnOnce(Option<&[String]>) -> Result<PendingChangeReport, StoreError>,
) -> Result<PendingChangeReport, StoreError> {
    let head_at_recorded = skips_change_count(true, vcs, root, recorded);
    let nothing_pending = sync.is_some_and(|s| s.nothing_pending(index_root));
    let watched = sync.and_then(|s| s.pending_files(index_root));
    let narrows = head_at_recorded && (nothing_pending || watched.is_some()) && settled()?;
    if narrows && nothing_pending {
        return Ok(PendingChangeReport {
            counts: PendingChangeCounts::default(),
            sparse_unread: !sparse_reads(),
        });
    }
    count(watched.filter(|_| narrows).as_deref())
}
