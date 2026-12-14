use crate::delay::{cold_build_knob_wait, wait_cold_build_delay};
use crate::run_cold_build::run_cold_build;
use builder_admission::admit_cold_build;
use builder_folder::release_writer_lock_in;
use builder_holds::{HoldKey, ServiceShared};
use host_lock::writer::REBUILD_LOCK_FILE;
use index_project::{build_project_index, ProjectIndexError};
use index_types::{IndexOptions, IndexResult};
use index_data::IndexProgress;
use shared_paths::canonical_path;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use watch_sync_errors::WatchSyncError;

/// The cold-build job `id` of `root`'s index in `folder` (the job's): `job` over the service's environment lookup and
/// its stop-aware wait.
pub(crate) fn cold_build_job(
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

/// Builds the index of `key`'s root in `key`'s folder from nothing (`compose`) with that folder's `rebuild.pid` taken
/// in mode `cold-build`, so no other process's hold opens the root while it is half written (this builder's own
/// `ensure` answers `building` from its `building` set). With `rebuild.pid` taken it reads the delay knob through
/// `lookup` and waits any delay with `sleep`. Whatever the outcome the root stops counting as building when the job
/// ends, except after an explicit build (below), whose key stays in `building` for its waiter (`await_explicit_build`)
/// to take out after its `errors.log` step and its release of `writer.pid`, so no `ensure` of this builder holds the
/// root, and shares that `writer.pid`, in between. A failed build is remembered, so `ensure` answers `none` for it
/// until this builder restarts; a build that panics frees `rebuild.pid` and is a failed build. Another live process
/// holding `rebuild.pid` is contention, not a failed build. Unless the build is an explicit one (below), one refusal
/// comes before `rebuild.pid` is taken, and it is not a failed build, since nothing was tried: the admission applied
/// when the job was queued (`admit_cold_build`), run again on what the root names now with the service's home and as
/// plain when `plain_cold_builds` held its key, which it takes out (a root moved, a plain one now inside git, unsafe,
/// sensitive or not a directory is not built). A refusal of a root that still resolves to itself also frees a
/// `rebuild.pid` of this process's there (one its caller handed over, as `rehold_root` does), so nothing reports a
/// rebuild of a root nobody is building. A build an explicit `init` or `index` queued (its key in `explicit_builds`,
/// taken out here) pushes its kept progress reports to the requests attached to it (`run_cold_build`) and runs no
/// admission: the builder takes any root it is asked for (spec rule 40), the server having refused an unsafe one
/// before asking unless `--force` overrode it (cli-index run_init.rs:37 and run_index.rs:35, as the fork does).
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
    F: FnOnce(
        &Path,
        &Path,
        &IndexOptions<'_>,
        Duration,
        &mut dyn FnMut(&IndexProgress),
        Option<&AtomicBool>,
    ) -> Result<IndexResult, ProjectIndexError>,
{
    let path = Path::new(&key.root);
    let folder = key.folder.as_deref();
    // `key` is the one the job was queued under, so this finds it even when the root now resolves elsewhere.
    let (plain, explicit) = {
        let mut state = shared.lock();
        (state.plain_cold_builds.remove(&key), state.explicit_builds.remove(&key))
    };
    let admitted = if explicit { Ok(()) } else { admit_cold_build(&shared_git::default_vcs(), path, plain, shared.options.home.as_deref()) };
    // `Err` is a refusal: the build was not tried. A `rebuild.pid` of this process's that a caller handed over is freed
    // before the root leaves `building`; not through a root now resolving elsewhere, whose lock is another root's.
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
    // The queued key, not what the root resolves to now, so a root since swapped for a link stops counting as building.
    // An explicit build's key is its waiter's to take out.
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

/// Lets tests drive `job` of the default folder with a fake knob lookup, sleep and build; its admission reads
/// `shared`'s home.
#[cfg(feature = "test-support")]
pub fn job_with<L, S, F>(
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
    F: FnOnce(
        &Path,
        &Path,
        &IndexOptions<'_>,
        Duration,
        &mut dyn FnMut(&IndexProgress),
        Option<&AtomicBool>,
    ) -> Result<IndexResult, ProjectIndexError>,
{
    job(shared, id, HoldKey { root: root.to_string(), folder: None }, lookup, sleep, compose)
}
