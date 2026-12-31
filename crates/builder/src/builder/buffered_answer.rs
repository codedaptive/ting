use super::job_outcome::JobOutcome;
use super::pre_install_replay::PreInstallReplay;
use ::index::{new_index_result, SyncResult};
use ::watch_sync::WatchSyncError;

pub(super) fn buffered_answer(
    replay: PreInstallReplay,
    await_job: impl FnOnce(&str) -> JobOutcome,
) -> Result<SyncResult, WatchSyncError> {
    match replay {
        PreInstallReplay::Job(id) => match await_job(&id)? {
            Some(synced) => Ok(synced),
            None => Ok(nothing_synced()),
        },
        PreInstallReplay::Nothing => Ok(nothing_synced()),
        PreInstallReplay::Lost(reason) => Err(WatchSyncError::Failed(reason)),
    }
}

fn nothing_synced() -> SyncResult {
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(0, 0.0),
        warnings: Vec::new(),
    }
}
