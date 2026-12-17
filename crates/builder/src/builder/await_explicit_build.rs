use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::await_registered_job::await_registered_job;
use super::build_size_of::build_size_of;
use super::detach_progress_request::detach_progress_request;
use super::explicit_build::ExplicitBuild;
use super::job_start::JobStart;
use super::hold_key::HoldKey;
use super::queue_places_due::queue_places_due;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::take_writer_in::take_writer_in;
use crate::folder::{index_folder, release_writer_lock_in};
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::index::{update_index_error_log, IndexResult};
use ::shared::git::default_vcs;
use ::store::location::index_dir_in;
use ::watch_sync::WatchSyncError;

pub(super) fn await_explicit_build(
    shared: &ServiceShared,
    root: &Path,
    key: HoldKey,
    rebuild_handed: bool,
    quiet: bool,
    request: u64,
) -> Result<ExplicitBuild, WatchSyncError> {
    let folder = key.folder.as_deref();
    let mode = if rebuild_handed { "index" } else { "init" };
    if let Err(refusal) = take_writer_in(root, folder, mode) {
        return unbuilt(shared, root, &key, rebuild_handed, refusal);
    }
    let size = build_size_of(&default_vcs(), root);
    let mut state = shared.lock();
    let id = match state.queue.enqueue_cold_build(&key.root, folder, size) {
        Ok(id) => id,
        Err(e) => {
            drop(state);
            let failed = WatchSyncError::Failed(format!("could not queue the build of {}: {e}", key.root));
            return unbuilt(shared, root, &key, rebuild_handed, failed);
        }
    };
    if rebuild_handed {
        state.rebuild_keys.insert(key.clone());
    }
    state.explicit_builds.insert(key.clone());
    state.progress_requests.entry(id.clone()).or_default().push(request);
    *state.waiters.entry(id.clone()).or_default() += 1;
    let due = queue_places_due(&mut state);
    shared.send_places_after_unlock(state, due);
    shared.notify();
    let (mut state, outcome) = await_registered_job(shared, shared.lock(), &id, None, &|_| None);
    if rebuild_handed {
        state.rebuild_keys.remove(&key);
    }
    detach_progress_request(&mut state, &id, request);
    let built = state.builds.remove(&id);
    let start = state.job_starts.remove(&id);
    let unfinished = built.is_none() && job_unfinished(&state, &id);
    drop(state);
    let answer = match (built, start) {
        (Some(result), _) if quiet => Ok(ExplicitBuild::Built(result)),
        (Some(result), _) => write_error_log(root, &key, &result).map(|()| ExplicitBuild::Built(result)),
        (None, Some(JobStart::AlreadyInitialized)) => Ok(ExplicitBuild::AlreadyInitialized),
        (None, Some(JobStart::Seeded)) => Ok(ExplicitBuild::Seeded),
        (None, None) => Err(outcome
            .err()
            .unwrap_or_else(|| WatchSyncError::Failed(format!("the build of {} gave no result", key.root)))),
    };
    if unfinished {
        return answer;
    }
    finish(shared, root, &key, answer)
}

fn unbuilt(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    rebuild_handed: bool,
    error: WatchSyncError,
) -> Result<ExplicitBuild, WatchSyncError> {
    if rebuild_handed {
        release_writer_lock_in(root, key.folder.as_deref(), REBUILD_LOCK_FILE);
    }
    finish(shared, root, key, Err(error))
}

fn finish(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    answer: Result<ExplicitBuild, WatchSyncError>,
) -> Result<ExplicitBuild, WatchSyncError> {
    release_writer_lock_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    shared.lock().building.remove(key);
    shared.notify();
    answer
}

fn job_unfinished(state: &ServiceState, id: &str) -> bool {
    state.queue.find_queued(|job| job.id == id).is_some()
}

fn write_error_log(root: &Path, key: &HoldKey, result: &IndexResult) -> Result<(), WatchSyncError> {
    let data_dir = index_dir_in(root, index_folder(key.folder.as_deref()).as_deref());
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0);
    update_index_error_log(&data_dir, result, now_ms)
        .map_err(|e| WatchSyncError::Failed(format!("could not write the error log of {}: {e}", key.root)))
}
