use crate::cold_build_job::cold_build_job;
use crate::finish_job::finish_job;
use crate::open_job::open_job;
use crate::seed::seed_job;
use crate::sync_job::sync_job;
use builder_holds::{kind_name, JobEvent, JobOutcome, ServiceShared};
use builder_maintenance::maintenance_job;
use builder_queue::{JobKind, QueuedJob};
use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::time::Duration;
use watch_sync_errors::WatchSyncError;

/// How long the runner sleeps with nothing waiting: a queued job wakes it at once, so this only bounds a missed
/// wake-up.
const IDLE_RECHECK: Duration = Duration::from_secs(1);

/// The runner's loop until `stop`: lease the next ready job (SYNC before cold builds before maintenance,
/// `BuilderQueue::lease`), run it with the lock released (`run_job`), write its start and end into `builder.log`,
/// then finish it in the queue and wake its waiters (`finish_job`). A job that panics is caught (`catch_job_panic`)
/// and ends and finishes as `Failed` with the panic's message, and the runner goes on to the next job. With nothing
/// ready it sleeps until a job is queued or the first retry's backoff has passed (`BuilderQueue::ready_at`). A job
/// running when `stop` comes gets the stop's grace to end, then is left held.
pub fn run_jobs(shared: Arc<ServiceShared>) {
    let mut state = shared.lock();
    while !state.stopping {
        let Some(job) = state.queue.lease() else {
            let now = shared.options.clock.now_ms();
            let wait =
                state.queue.ready_at().map_or(IDLE_RECHECK, |at| Duration::from_millis(at.saturating_sub(now).max(1)));
            state = shared.wait(state, wait);
            continue;
        };
        drop(state);
        shared.job_line(&JobEvent::Start { kind: job.kind, root: job.root.clone() });
        let outcome = catch_job_panic(&job, || run_job(&shared, &job));
        let error = outcome.as_ref().err().map(|e| e.message().to_string());
        shared.job_line(&JobEvent::End { kind: job.kind, root: job.root.clone(), error });
        state = shared.lock();
        let notes = finish_job(&mut state, &job, outcome);
        shared.notify();
        if !notes.is_empty() {
            drop(state);
            notes.iter().for_each(|line| shared.log(line));
            state = shared.lock();
        }
    }
    state.runner_done = true;
    shared.notify();
}

/// The body of each kind that exists: a root's writable open (`open_job`), a cold build (`cold_build_job`), a seed
/// from a sibling's index (`seed_job`), a caller's sync, a catch-up and a watcher's sync (`sync_job`), and individual
/// maintenance steps (`maintenance_job`). Maintenance records completed, failed and unavailable steps by job id.
/// Recovery, teardown and housekeeping fail as not available yet; those jobs are finished and logged rather than kept.
pub(crate) fn run_job(shared: &Arc<ServiceShared>, job: &QueuedJob) -> JobOutcome {
    match job.kind {
        JobKind::Open => open_job(shared, &job.root, job.folder.as_deref()).map(|()| None),
        JobKind::ColdBuild => cold_build_job(shared, &job.id, &job.root, job.folder.as_deref()).map(|()| None),
        JobKind::Seed => seed_job(shared, job).map(|()| None),
        JobKind::Sync | JobKind::CatchUp | JobKind::WatchSync => sync_job(shared, job).map(Some),
        JobKind::MaintainCleanUp
        | JobKind::MaintainTruncateWal
        | JobKind::MaintainRemoveGone
        | JobKind::MaintainPins => maintenance_job(shared, job),
        JobKind::Recover | JobKind::Teardown | JobKind::Housekeeping => {
            Err(WatchSyncError::Failed(format!("{} jobs are not available yet", kind_name(job.kind))))
        }
    }
}

/// What `run` answers for `job`, or, when it panics, a `Failed` naming the job's kind, its root and the panic's
/// message. Unwinding past `run` is safe to assert: the service state it may have touched sits behind a lock whose
/// every taker reads through poisoning (`ServiceShared::lock`).
pub(crate) fn catch_job_panic(job: &QueuedJob, run: impl FnOnce() -> JobOutcome) -> JobOutcome {
    catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|payload| {
        Err(WatchSyncError::Failed(format!(
            "the {} job of {} panicked: {}",
            kind_name(job.kind),
            job.root,
            panic_message(payload.as_ref())
        )))
    })
}

/// The `&str` or `String` a panic carried (what `panic!` with a message gives), else a fixed text.
pub(crate) fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic with no message".to_string())
}
