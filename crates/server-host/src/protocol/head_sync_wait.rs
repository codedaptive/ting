use crate::builder::{BuilderFreshSync, ProjectBuilder};
use ::builder::FreshnessCheck;
use ::server_core::protocol::{FreshSync, FreshSyncError, FreshSyncRace};
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const CHECK_NOT_ANSWERED: &str = "the index may be behind HEAD: the check of HEAD did not answer within the call's time bound";
const SYNC_IN_PROGRESS: &str = "the index is behind HEAD: a sync to HEAD is in progress and did not finish within the call's time bound";
const SYNC_FAILED: &str = "the index is behind HEAD: its sync to HEAD failed";

pub(super) fn head_sync_wait(
    builder: &Arc<dyn ProjectBuilder>,
    revision_recorded: Box<dyn FnOnce() -> bool + Send>,
    root: &Path,
    folder: Option<&str>,
    bound: Duration,
) -> Option<&'static str> {
    let deadline = Instant::now() + bound;
    let (send, check) = mpsc::channel();
    let client = Arc::clone(builder);
    let path = root.to_owned();
    let key = folder.map(str::to_owned);
    std::thread::spawn(move || {
        let _ = send.send(client.check_freshness_in(&path, key.as_deref()));
    });
    wait_for_head(builder, revision_recorded, root, folder, check, deadline)
}

fn wait_for_head(
    builder: &Arc<dyn ProjectBuilder>,
    revision_recorded: Box<dyn FnOnce() -> bool + Send>,
    root: &Path,
    folder: Option<&str>,
    check: mpsc::Receiver<Option<Result<FreshnessCheck, WatchSyncError>>>,
    deadline: Instant,
) -> Option<&'static str> {
    let remaining = || deadline.saturating_duration_since(Instant::now());
    match check.recv_timeout(remaining()) {
        Err(_) | Ok(Some(Err(_))) => {
            if remaining().is_zero() {
                return Some(CHECK_NOT_ANSWERED);
            }
            let (send, answer) = mpsc::channel();
            std::thread::spawn(move || {
                if Instant::now() < deadline {
                    let _ = send.send(revision_recorded());
                }
            });
            return match answer.recv_timeout(remaining()) {
                Ok(false) => None,
                Ok(true) | Err(_) => Some(CHECK_NOT_ANSWERED),
            };
        }
        Ok(None) | Ok(Some(Ok(FreshnessCheck::Current))) => return None,
        Ok(Some(Ok(FreshnessCheck::SyncQueued))) => {}
    }
    let sync = BuilderFreshSync::new_in(Arc::clone(builder), folder.map(str::to_string));
    match sync.sync_racing(root, remaining()) {
        FreshSyncRace::Done(Ok(_)) => None,
        FreshSyncRace::StillRunning(_) | FreshSyncRace::Done(Err(FreshSyncError::LockContended(_))) => {
            Some(SYNC_IN_PROGRESS)
        }
        FreshSyncRace::Done(Err(_)) => Some(SYNC_FAILED),
    }
}

#[cfg(test)]
#[path = "head_sync_wait_tests.rs"]
mod head_sync_wait_tests;
