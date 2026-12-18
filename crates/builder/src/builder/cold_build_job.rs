use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::admit_cold_build::admit_cold_build;
use super::cold_build_delay_wait::wait_cold_build_delay;
use super::cold_build_knob_wait::cold_build_knob_wait;
use super::cold_start::ColdStart;
use super::decide_cold_start::decide_cold_start;
use super::hold_key::HoldKey;
use super::job_start::JobStart;
use super::nearest_source::nearest_source;
use super::seed_now::seed_now;
use super::queue_cold_build::enqueue_cold_build;
use super::run_cold_build::run_cold_build;
use super::service_shared::ServiceShared;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::shared::git::canonical_path;
use ::index::build_project_index;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::IndexResult;
use ::index::ProjectIndexError;
use ::watch_sync::WatchSyncError;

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
            wait_cold_build_delay(shared, id, delay, || {});
        },
        build_project_index,
        &|path, folder| nearest_source(path, folder),
    )
}

fn job<L, S, F>(
    shared: &ServiceShared,
    id: &str,
    key: HoldKey,
    lookup: L,
    sleep: S,
    compose: F,
    find: &dyn Fn(&Path, Option<&str>) -> Option<(PathBuf, PathBuf)>,
) -> Result<(), WatchSyncError>
where
    L: FnOnce(&str) -> Option<String>,
    S: FnOnce(Duration),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    let path = Path::new(&key.root);
    let folder = key.folder.as_deref();
    let (plain, explicit, fallback, rebuild) = {
        let mut state = shared.lock();
        (
            state.plain_cold_builds.remove(&key),
            state.explicit_builds.remove(&key),
            state.seed_fallbacks.remove(id),
            state.rebuild_jobs.contains(id),
        )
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
            if !fallback && !rebuild {
                let decision = decide_cold_start(&shared.options.state_dir, path, folder, find);
                if let Some(start) = start_without_build(shared, id, &key, explicit, plain, decision)? {
                    return Ok(Some(start));
                }
            }
            run_cold_build(
                shared,
                id,
                explicit,
                path,
                folder,
                || cold_build_knob_wait(lookup, sleep),
                compose,
            )
        });
    let mut state = shared.lock();
    if state.cancelled(id) {
        return Ok(());
    }
    if state.base_moving.contains(&key) {
        if explicit {
            state.explicit_builds.insert(key.clone());
        }
        if plain {
            state.plain_cold_builds.insert(key);
        }
        if fallback {
            state.seed_fallbacks.insert(id.to_owned());
        }
        return Ok(());
    }
    let result = finish_build(&mut state, id, key, explicit, outcome);
    drop(state);
    shared.notify();
    result
}

fn finish_build(
    state: &mut super::service_state::ServiceState,
    id: &str,
    key: HoldKey,
    explicit: bool,
    outcome: Result<Result<Option<JobStart>, WatchSyncError>, String>,
) -> Result<(), WatchSyncError> {
    if matches!(outcome, Ok(Err(WatchSyncError::Failed(_) | WatchSyncError::NotHeld(_)))) {
        state.failed_builds.insert(key.clone());
    }
    let result = outcome.unwrap_or_else(|refusal| Err(WatchSyncError::Failed(refusal)));
    if JobStart::releases_claim(explicit, result.as_ref().ok().and_then(Option::as_ref)) {
        state.building.remove(&key);
    }
    if let Some(start) = result?.filter(|_| explicit && state.waiters.contains_key(id)) {
        record_start(state, id, key, start);
    }
    Ok(())
}

fn record_start(state: &mut super::service_state::ServiceState, id: &str, key: HoldKey, start: JobStart) {
    if let JobStart::Handed(next) = &start {
        state.explicit_builds.insert(key);
        *state.waiters.entry(next.clone()).or_default() += 1;
        if let Some(requests) = state.progress_requests.remove(id) {
            state.progress_requests.insert(next.clone(), requests);
        }
    }
    state.job_starts.insert(id.to_owned(), start);
}

#[cfg(test)]
#[path = "seed_fallback_tests.rs"]
mod seed_fallback_tests;

fn start_without_build(
    shared: &ServiceShared,
    id: &str,
    key: &HoldKey,
    explicit: bool,
    plain: bool,
    decision: ColdStart,
) -> Result<Option<JobStart>, WatchSyncError> {
    let root = &key.root;
    let source = match decision {
        ColdStart::AlreadyBuilt => {
            shared.log(&format!("The index of {root} finished before its cold build started; nothing was built."));
            return Ok(Some(JobStart::AlreadyInitialized));
        }
        ColdStart::Build => return Ok(None),
        ColdStart::Seed(source) => source.to_string_lossy().into_owned(),
    };
    let seed = shared.lock().queue.start_seed(id, &source);
    let Some(seed) = seed else { return Ok(None) };
    shared.notify();
    let path = Path::new(root);
    let folder = key.folder.as_deref();
    if explicit {
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
    }
    let seeded = seed_now(shared, &seed);
    if shared.lock().cancelled(id) {
        return Ok(None);
    }
    let retaken = if explicit { super::take_writer_in::take_writer_in(path, folder, "init") } else { Ok(()) };
    match (seeded, retaken) {
        (Ok(()), Ok(())) => Ok(Some(JobStart::Seeded)),
        (Ok(()), Err(e)) => {
            shared.log(&format!("Could not retake writer.pid after seeding {root}: {}", e.message()));
            Ok(Some(JobStart::Seeded))
        }
        (Err(_), Err(e)) => Err(WatchSyncError::LockUnavailable(e.message().to_owned())),
        (Err(e), Ok(())) => {
            shared.log(&format!(
                "The seed of {root} from {source} at job start failed: {}; building it cold.",
                e.message()
            ));
            let mut state = shared.lock();
            if state.cancelled(id) {
                return Ok(None);
            }
            let next = enqueue_cold_build(&mut state, key, plain)?;
            state.seed_fallbacks.insert(next.clone());
            Ok(Some(JobStart::Handed(next)))
        }
    }
}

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
    job(shared, id, HoldKey { root: root.to_string(), folder: None }, lookup, sleep, compose, &|_, _| None)
}
