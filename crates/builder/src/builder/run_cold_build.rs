use std::ops::ControlFlow;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use super::build_outcome::build_outcome;
use super::clear_layer_failure::clear_layer_failure;
use super::hold_key::HoldKey;
use super::job_cold_reservation::JobColdReservation;
use super::job_start::JobStart;
use super::panic_message::panic_message;
use super::progress_thinning::ProgressThinning;
use super::push_build_progress::push_build_progress;
use super::service_shared::ServiceShared;
use crate::folder::{foreign_index_refusal, index_folder, release_writer_lock_in, try_acquire_writer_lock_in};
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::git::{canonical_path, default_vcs};
use ::store::location::database_path_in;
use ::index::ColdReservations;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::IndexResult;
use super::build_failure::BuildFailure;
use ::watch_sync::WatchSyncError;

const COLD_BUILD_BUSY_TIMEOUT: Duration = Duration::from_secs(30);

pub(super) fn run_cold_build<W, F>(
    shared: &ServiceShared,
    id: &str,
    explicit: bool,
    root: &Path,
    folder: Option<&str>,
    wait: W,
    compose: F,
) -> Result<Option<JobStart>, WatchSyncError>
where
    W: FnOnce(),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, BuildFailure>,
{
    match try_acquire_writer_lock_in(root, folder, "cold-build", REBUILD_LOCK_FILE) {
        Ok(WriterAcquire::Acquired { .. }) => clear_layer_failure(
            shared,
            &HoldKey { root: root.to_string_lossy().into_owned(), folder: folder.map(str::to_owned) },
        ),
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
    let cancel = shared.lock().cancellations.get(id).cloned();
    if cancel.as_ref().is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Acquire)) {
        release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
        return Err(WatchSyncError::Failed(format!("the cold build of {} was stopped before it began", root.display())));
    }
    if let Some(message) = foreign_index_refusal(root, index_folder(folder).as_deref(), "the cold build") {
        release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
        return Err(WatchSyncError::Failed(message));
    }
    let db_path = database_path_in(root, index_folder(folder).as_deref());
    let vcs = default_vcs();
    let reservation = JobColdReservation { book: &shared.cold_reservations, id };
    let options = IndexOptions {
        cold_reservations: Some(&reservation),
        ..super::cold_build_options(root, folder, &vcs)
    };
    let explicit = explicit.then_some(id);
    let mut thinning = ProgressThinning::default();
    let mut report = |progress: &IndexProgress| {
        if let Some(id) = explicit {
            if thinning.keep(progress, Instant::now()) {
                push_build_progress(shared, id, progress);
            }
        }
    };
    let mut acquired = false;
    let composed = AssertUnwindSafe(|| {
        let rebuild = ::store::Store::needs_rebuild(&db_path);
        if rebuild && explicit.is_none() {
            super::take_writer_in::take_writer_in(root, folder, "index")?;
            acquired = true;
        }
        let built = match super::rebuild_own_layer::rebuild_own_layer(shared, id, root, folder)? {
            ControlFlow::Break(next) => return Ok(ControlFlow::Break(next)),
            ControlFlow::Continue(Some(result)) => Ok(result),
            ControlFlow::Continue(None) if rebuild => super::rebuild_beside::rebuild_beside(&db_path, |at| {
                compose(root, at, &options, COLD_BUILD_BUSY_TIMEOUT, &mut report, cancel.as_deref())
            }),
            ControlFlow::Continue(None) => compose(root, &db_path, &options, COLD_BUILD_BUSY_TIMEOUT, &mut report, cancel.as_deref()),
        };
        if built.is_ok() {
            check_built_lineage(shared, root, &db_path)?;
        }
        Ok::<_, WatchSyncError>(ControlFlow::Continue(built))
    });
    let outcome = catch_unwind(composed);
    reservation.release();
    if acquired {
        release_writer_lock_in(root, folder, ::host_lock::writer::WRITER_LOCK_FILE);
    }
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    let built = match outcome {
        Ok(Ok(ControlFlow::Break(next))) => return Ok(Some(JobStart::Handed(next))),
        Ok(Ok(ControlFlow::Continue(built))) => built,
        Ok(Err(error)) => return Err(error),
        Err(payload) => {
            return Err(WatchSyncError::Failed(format!(
                "the cold build of {} panicked: {}",
                root.display(),
                panic_message(payload.as_ref())
            )));
        }
    };
    if let Err(error) = &built {
        error
            .warnings
            .iter()
            .for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
    }
    if let Ok(result) = &built {
        result
            .warnings
            .iter()
            .for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
        let mut state = shared.lock();
        if state.waiters.contains_key(id) {
            state.builds.insert(id.to_string(), result.clone());
        }
    }
    build_outcome(built).map(|()| None)
}

fn check_built_lineage(shared: &ServiceShared, root: &Path, db_path: &Path) -> Result<(), WatchSyncError> {
    let Some(over) = super::lineage_refusal::lineage_refusal(root) else {
        return Ok(());
    };
    match ::index::discard_project_index(db_path) {
        Ok(None) => {}
        Ok(Some(warning)) => shared.log(&format!("{}: {warning}", root.display())),
        Err(error) => shared.log(&format!("could not discard {}: {error}", db_path.display())),
    }
    Err(WatchSyncError::Failed(over.message()))
}
