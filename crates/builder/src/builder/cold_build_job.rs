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
use crate::{JobKind, QueuedJob};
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
            wait_cold_build_delay(shared, delay, || {});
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
    let (plain, explicit, rebuild) = {
        let mut state = shared.lock();
        (
            state.plain_cold_builds.remove(&key),
            state.explicit_builds.remove(&key),
            state.rebuild_keys.contains(&key),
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
            if !rebuild {
                let decision = decide_cold_start(&shared.options.state_dir, path, folder, find);
                if let Some(start) = start_without_build(shared, id, &key, explicit, decision)? {
                    let mut state = shared.lock();
                    if explicit && state.waiters.contains_key(id) {
                        state.job_starts.insert(id.to_owned(), start);
                    }
                    return Ok(());
                }
            }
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
    if matches!(outcome, Ok(Err(WatchSyncError::Failed(_) | WatchSyncError::NotHeld(_)))) {
        state.failed_builds.insert(key);
    }
    drop(state);
    shared.notify();
    outcome.unwrap_or_else(|refusal| Err(WatchSyncError::Failed(refusal)))
}

fn start_without_build(
    shared: &ServiceShared,
    id: &str,
    key: &HoldKey,
    explicit: bool,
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
    if !shared.lock().queue.hold_also_root(id, &source) {
        return Ok(None);
    }
    let seed = QueuedJob {
        id: id.to_owned(),
        kind: JobKind::Seed,
        root: root.clone(),
        folder: key.folder.clone(),
        also_roots: vec![source.clone()],
        paths: vec![],
        attempt: 0,
        not_before_ms: 0,
        size: Default::default(),
    };
    let path = Path::new(root);
    let folder = key.folder.as_deref();
    if explicit {
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
    }
    let seeded = seed_now(shared, &seed);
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
            Ok(None)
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
