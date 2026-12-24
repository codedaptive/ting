use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::admit_cold_build::admit_cold_build;
use super::cold_build_delay_wait::wait_cold_build_delay;
use super::cold_build_knob_wait::cold_build_knob_wait;
use super::cold_build_refusal::ColdBuildRefusal;
use super::decide_cold_start::decide_cold_start;
use super::finish_build::finish_build;
use super::hold_key::HoldKey;
use super::job_start::JobStart;
use super::nearest_source::nearest_source;
use super::run_cold_build::run_cold_build;
use super::lineage_refusal::lineage_refusal;
use super::service_shared::ServiceShared;
use super::start_without_build::start_without_build;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::git::canonical_path;
use ::index::build_project_index;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::IndexResult;
use super::build_failure::BuildFailure;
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
        |root, db_path, options, timeout, report, cancel| match &shared.options.worker {
            Some(command) => super::run_in_worker::run_in_worker(
                shared, command, super::WorkerJob::ColdBuild {
                    id: id.to_owned(),
                    root: root.to_owned(),
                    folder: folder.map(str::to_owned),
                    db_path: db_path.to_owned(),
                    busy_timeout_ms: u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX),
                }, report, cancel,
            ),
            None => build_project_index(root, db_path, options, timeout, report, cancel).map_err(Into::into),
        },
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
        -> Result<IndexResult, BuildFailure>,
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
    let admitted = match lineage_refusal(path) {
        Some(over) => Err(ColdBuildRefusal { git: false, reason: over.message() }),
        None if explicit => Ok(()),
        None => admit_cold_build(path, plain, shared.options.home.as_deref()),
    };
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
    settle_build(shared, id, key, (explicit, plain, fallback), outcome)
}

fn settle_build(
    shared: &ServiceShared,
    id: &str,
    key: HoldKey,
    (explicit, plain, fallback): (bool, bool, bool),
    outcome: Result<Result<Option<JobStart>, WatchSyncError>, String>,
) -> Result<(), WatchSyncError> {
    let mut state = shared.lock();
    if state.cancelled(id) {
        return Ok(());
    }
    if let Some(clock) = state.job_clocks.get_mut(id).filter(|_| matches!(outcome, Ok(Ok(_)))) {
        clock.ended = true;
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
        -> Result<IndexResult, BuildFailure>,
{
    job(shared, id, HoldKey { root: root.to_string(), folder: None }, lookup, sleep, compose, &|_, _| None)
}
