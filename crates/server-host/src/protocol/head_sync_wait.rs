use super::call_wait_record::call_wait_record;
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
    id: &serde_json::Value,
) -> Option<&'static str> {
    let started = Instant::now();
    let (send, check) = mpsc::channel();
    let client = Arc::clone(builder);
    let path = root.to_owned();
    let key = folder.map(str::to_owned);
    std::thread::spawn(move || {
        let _ = send.send(client.check_freshness_in(&path, key.as_deref()));
    });
    let (detail, waited) = wait_for_head(builder, revision_recorded, root, folder, check, started, bound);
    if let Some(waited) = waited {
        call_wait_record(&mut std::io::stderr(), id, root, waited);
    }
    detail
}

fn wait_for_head(
    builder: &Arc<dyn ProjectBuilder>,
    revision_recorded: Box<dyn FnOnce() -> bool + Send>,
    root: &Path,
    folder: Option<&str>,
    check: mpsc::Receiver<Option<Result<FreshnessCheck, WatchSyncError>>>,
    started: Instant,
    bound: Duration,
) -> (Option<&'static str>, Option<Duration>) {
    let deadline = started + bound;
    let remaining = || deadline.saturating_duration_since(Instant::now());
    match check.recv_timeout(remaining()) {
        Err(_) => return (unanswered_check(revision_recorded, deadline), Some(started.elapsed())),
        Ok(Some(Err(_))) => return (unanswered_check(revision_recorded, deadline), None),
        Ok(None) | Ok(Some(Ok(FreshnessCheck::Current))) => return (None, None),
        Ok(Some(Ok(FreshnessCheck::SyncQueued))) => {}
    }
    let sync = BuilderFreshSync::new_in(Arc::clone(builder), folder.map(str::to_string));
    let race_started = Instant::now();
    let race = sync.sync_racing(root, remaining());
    let waited = race_started.elapsed();
    let detail = match race {
        FreshSyncRace::Done(Ok(_)) => None,
        FreshSyncRace::StillRunning(_) | FreshSyncRace::Done(Err(FreshSyncError::LockContended(_))) => {
            Some(SYNC_IN_PROGRESS)
        }
        FreshSyncRace::Done(Err(_)) => Some(SYNC_FAILED),
    };
    (detail, Some(waited))
}

fn unanswered_check(
    revision_recorded: Box<dyn FnOnce() -> bool + Send>,
    deadline: Instant,
) -> Option<&'static str> {
    if Instant::now() >= deadline {
        return Some(CHECK_NOT_ANSWERED);
    }
    let (send, answer) = mpsc::channel();
    std::thread::spawn(move || {
        if Instant::now() < deadline {
            let _ = send.send(revision_recorded());
        }
    });
    match answer.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(false) => None,
        Ok(true) | Err(_) => Some(CHECK_NOT_ANSWERED),
    }
}

#[cfg(test)]
#[path = "head_sync_wait_tests.rs"]
mod head_sync_wait_tests;
