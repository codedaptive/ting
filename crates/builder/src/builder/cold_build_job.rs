//! `cold_build_job`: the body of a `cold-build` job (4fdda779 seed-host.ts:75-83 for the admission).

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::admit_cold_build::admit_cold_build;
use super::cold_build_delay_wait::wait_cold_build_delay;
use super::cold_build_knob_wait::cold_build_knob_wait;
use super::hold_key::HoldKey;
use super::run_cold_build::run_cold_build;
use super::service_shared::ServiceShared;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::git::canonical_path;
use ::index::build_project_index;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::IndexResult;
use ::index::ProjectIndexError;
use ::watch_sync::WatchSyncError;

/// The cold-build job `id` of `root`'s index in `folder` (the job's): `job` over the service's environment lookup and
/// its stop-aware wait.
pub(super) fn cold_build_job(
    shared: &ServiceShared,
    id: &str,
    root: &str,
    folder: Option<&str>,
) -> Result<(), WatchSyncError> {
    job(
        shared,
        id,
        HoldKey { root: root.to_string(), folder: folder.map(str::to_owned) },
        |name| (shared.options.env)(name),
        |delay| {
            wait_cold_build_delay(shared, delay, || {});
        },
        build_project_index,
    )
}

fn job<L, S, F>(
    shared: &ServiceShared,
    id: &str,
    key: HoldKey,
    lookup: L,
    sleep: S,
    compose: F,
) -> Result<(), WatchSyncError>
where
    L: FnOnce(&str) -> Option<String>,
    S: FnOnce(Duration),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    let path = Path::new(&key.root);
    let folder = key.folder.as_deref();
    let (plain, explicit) = {
        let mut state = shared.lock();
        (state.plain_cold_builds.remove(&key), state.explicit_builds.remove(&key))
    };
    let admitted = if explicit { Ok(()) } else { admit_cold_build(path, plain, shared.options.home.as_deref()) };
    let outcome = admitted
        .map_err(|refusal| {
            if canonical_path(path) == path {
                release_writer_lock_in(path, folder, REBUILD_LOCK_FILE);
            }
            format!("the cold build was not started: {}", refusal.reason)
        })
        .map(|()| {
            run_cold_build(
                shared,
                explicit.then_some(id),
                path,
                folder,
                || cold_build_knob_wait(lookup, sleep),
                compose,
            )
        });
    let mut state = shared.lock();
    if !explicit {
        state.building.remove(&key);
    }
    if !matches!(outcome, Ok(Ok(_))) {
        state.open_intents.remove(&key);
    }
    if matches!(outcome, Ok(Err(WatchSyncError::Failed(_) | WatchSyncError::NotHeld(_)))) {
        state.failed_builds.insert(key);
    }
    drop(state);
    shared.notify();
    outcome.unwrap_or_else(|refusal| Err(WatchSyncError::Failed(refusal)))
}

/// Lets tests drive `job` of the default folder with a fake knob lookup, sleep and build; its admission reads
/// `shared`'s home.
#[cfg(test)]
pub(super) fn job_with<L, S, F>(
    shared: &ServiceShared,
    id: &str,
    root: &str,
    lookup: L,
    sleep: S,
    compose: F,
) -> Result<(), WatchSyncError>
where
    L: FnOnce(&str) -> Option<String>,
    S: FnOnce(Duration),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    job(shared, id, HoldKey { root: root.to_string(), folder: None }, lookup, sleep, compose)
}
