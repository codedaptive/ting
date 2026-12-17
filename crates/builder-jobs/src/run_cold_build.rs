use crate::progress::{build_outcome, push_build_progress, ProgressThinning};
use crate::runner::panic_message;
use builder_folder::{index_folder, release_writer_lock_in, try_acquire_writer_lock_in};
use builder_holds::ServiceShared;
use host_lock_writer::WriterAcquire;
use host_lock_rebuild::REBUILD_LOCK_FILE;
use index_types::{IndexOptions, IndexResult};
use index_project::{ProjectIndexError, COLD_BUILD_FILES_PER_BATCH};
use index_data::IndexProgress;
use shared_paths::canonical_path;
use shared_git::default_vcs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use store_location::database_path_in;
use watch_sync_errors::WatchSyncError;
use watcher_scope::project_index::project_scan_config_in;

/// Matches `Store::open_writer`'s 30 s (`WRITER_BUSY_TIMEOUT_SECS` is store-private).
/// Failed cold builds are expensive and `failed_builds` permits retry only after restart.
/// Holds and sync batches keep the short `BuilderTimings::store_busy_timeout`; watch-sync retries
/// with backoff.
const COLD_BUILD_BUSY_TIMEOUT: Duration = Duration::from_secs(30);

/// Caller-owned rebuild lock around the shared store/search build composition, all in the index folder `folder`
/// (None: the default folder; a named one also scans with `project_scan_config_in`, so the walk skips that folder).
/// `rebuild.pid` is taken with no service lock held: no other work of this builder takes it while the root is in
/// `building`. Once it is taken, `wait` runs (it reads the knob and waits its delay, as the fork reads and waits right
/// after taking it, 4fdda779 cold-build.ts:117);
/// a stop ends that wait and the build then goes on as any running job does (it gets the stop's grace to end, then
/// is left held). A `rebuild.pid` not taken never reads the knob nor waits. When taking it fails (an error, not
/// another process's live record), a `rebuild.pid` of this process's at a root that still resolves to itself (one a
/// caller handed over, as `index_root` does) is freed before the job fails; another process's record is never freed.
/// The job logs result warnings and failed-discard diagnostics, then classifies the engine's result. For an explicit
/// build (`explicit`, its job id) a result the engine returned, a success or not, is kept in `builds` under that id
/// while the job has a waiter, for the `init` or `index` that answers with it (`await_explicit_build`). Other builds
/// keep none, so a waiter that never takes a result leaves nothing behind. While an explicit build runs, each progress
/// report `ProgressThinning` keeps (one per build) is pushed to the requests attached to job `explicit`
/// (`push_build_progress`), from this job's thread, so each reaches the wire before the reply its waiter sends after
/// the job ends; other builds report to nothing. A `compose` that panics frees `rebuild.pid`, keeps no result and
/// fails the build with the panic's message.
pub(crate) fn run_cold_build<W, F>(
    shared: &ServiceShared,
    explicit: Option<&str>,
    root: &Path,
    folder: Option<&str>,
    wait: W,
    compose: F,
) -> Result<(), WatchSyncError>
where
    W: FnOnce(),
    F: FnOnce(
        &Path,
        &Path,
        &IndexOptions<'_>,
        Duration,
        &mut dyn FnMut(&IndexProgress),
        Option<&AtomicBool>,
    ) -> Result<IndexResult, ProjectIndexError>,
{
    match try_acquire_writer_lock_in(root, folder, "cold-build", REBUILD_LOCK_FILE) {
        Ok(WriterAcquire::Acquired { .. }) => {}
        Ok(WriterAcquire::Taken { .. }) => {
            return Err(WatchSyncError::LockUnavailable("another process holds rebuild.pid".into()));
        }
        Err(e) => {
            if canonical_path(root) == root {
                release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            }
            return Err(WatchSyncError::Failed(format!("could not take rebuild.pid: {e}")));
        }
    }
    wait();
    // Pin store/search placement for the shared build in the same folder as its lock files (`lock_path_in`).
    let db_path = database_path_in(root, index_folder(folder).as_deref());
    let vcs = default_vcs();
    let options = IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        scan: folder.map(|name| project_scan_config_in(root, name)),
        // Records HEAD as `indexed_at_commit`. None records no revision, so base_claim answers BaseMoving: a layer
        // over this base reads stale and no overlay is built.
        git: Some(&vcs),
        ..IndexOptions::default()
    };
    // Unwinding past `compose` is safe to assert: after a panic only `root` and `folder` are read, which it borrows
    // shared and cannot change.
    let mut thinning = ProgressThinning::default();
    let mut report = |progress: &IndexProgress| {
        if let Some(id) = explicit {
            if thinning.keep(progress, Instant::now()) {
                push_build_progress(shared, id, progress);
            }
        }
    };
    let composed = AssertUnwindSafe(|| compose(root, &db_path, &options, COLD_BUILD_BUSY_TIMEOUT, &mut report, None));
    let built = match catch_unwind(composed) {
        Ok(built) => built,
        Err(payload) => {
            release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            return Err(WatchSyncError::Failed(format!(
                "the cold build of {} panicked: {}",
                root.display(),
                panic_message(payload.as_ref())
            )));
        }
    };
    if let Err(error) = &built {
        error.warnings.iter().for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
    }
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    if let Ok(result) = &built {
        result.warnings.iter().for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
        if let Some(id) = explicit {
            let mut state = shared.lock();
            if state.waiters.contains_key(id) {
                state.builds.insert(id.to_string(), result.clone());
            }
        }
    }
    build_outcome(built.map_err(|error| error.error))
}
