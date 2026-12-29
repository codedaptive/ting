use super::watched_pending_files::watched_pending_files;
use super::watched_with_nothing_pending::watched_with_nothing_pending;
use super::{sync_files_changed, BuilderFreshSync};
use ::builder::PathsSync;
use ::server_core::protocol::{FreshSync, FreshSyncError, FreshSyncRace, PathsSyncRace, QueuePlace};
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

const SYNC_UNFINISHED: &str = "the sync did not finish";

impl FreshSync for BuilderFreshSync {
    fn hold(&self, root: &Path) {
        self.builder.ensure_in(root, root, self.folder.as_deref());
    }

    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        let folder = self.folder.as_deref();
        let answer = self.builder.sync_in(root, folder);
        *self.queued.lock().unwrap_or_else(PoisonError::into_inner) = match answer {
            Some(Err(WatchSyncError::NotHeld(_))) => self
                .builder
                .queue_place_in(root, folder, true)
                .filter(|place| *place != QueuePlace::NotQueued),
            _ => None,
        };
        let synced = answer.ok_or(FreshSyncError::NoBuilder)?.map_err(fresh_sync_error)?;
        if !synced.success || synced.cancelled {
            return Err(FreshSyncError::Failed(SYNC_UNFINISHED.into()));
        }
        Ok(sync_files_changed(&synced))
    }

    fn queued_place(&self) -> Option<QueuePlace> {
        self.queued.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn nothing_pending(&self, root: &Path) -> bool {
        watched_with_nothing_pending(self.builder.freshness_in(root, self.folder.as_deref()).as_ref())
    }

    fn pending_files(&self, root: &Path) -> Option<Vec<String>> {
        watched_pending_files(self.builder.freshness_in(root, self.folder.as_deref()).as_ref())
    }

    fn sync_within(&self, root: &Path, within: Duration) -> Result<usize, FreshSyncError> {
        match self.sync_racing(root, within) {
            FreshSyncRace::Done(answer) => answer,
            FreshSyncRace::StillRunning(_) => Err(FreshSyncError::Failed(format!(
                "the index builder did not answer within {} ms",
                within.as_millis()
            ))),
        }
    }

    fn sync_racing(&self, root: &Path, within: Duration) -> FreshSyncRace {
        race_sync(
            self,
            root,
            within,
            Self::sync_now,
            FreshSyncRace::Done,
            FreshSyncRace::StillRunning,
        )
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        let synced = self.builder.sync_paths_in(root, paths, self.folder.as_deref());
        synced.ok_or(FreshSyncError::NoBuilder)?.map_err(fresh_sync_error)
    }

    fn sync_paths_racing(&self, root: &Path, paths: &[String], within: Duration) -> PathsSyncRace {
        let paths = paths.to_vec();
        race_sync(
            self,
            root,
            within,
            move |handle, root| handle.sync_paths(root, &paths),
            PathsSyncRace::Done,
            PathsSyncRace::StillRunning,
        )
    }
}

fn race_sync<T: Send + 'static, R>(
    handle: &BuilderFreshSync,
    root: &Path,
    within: Duration,
    sync: impl FnOnce(&BuilderFreshSync, &Path) -> Result<T, FreshSyncError> + Send + 'static,
    done: fn(Result<T, FreshSyncError>) -> R,
    still_running: fn(mpsc::Receiver<Result<T, FreshSyncError>>) -> R,
) -> R {
    let worker = BuilderFreshSync {
        builder: Arc::clone(&handle.builder),
        folder: handle.folder.clone(),
        queued: Arc::clone(&handle.queued),
    };
    let root = root.to_path_buf();
    let (answer, answered) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = answer.send(sync(&worker, &root));
    });
    match answered.recv_timeout(within) {
        Ok(result) => done(result),
        Err(RecvTimeoutError::Timeout) => still_running(answered),
        Err(RecvTimeoutError::Disconnected) => done(Err(FreshSyncError::Failed("sync failed".into()))),
    }
}

fn fresh_sync_error(e: WatchSyncError) -> FreshSyncError {
    match e {
        WatchSyncError::LockUnavailable(m) => FreshSyncError::LockContended(m),
        e => FreshSyncError::Failed(e.message().to_string()),
    }
}
