use builder_holds::{HoldKey, JobOutcome, ServiceState};
use builder_queue::{JobKind, QueuedJob};
use std::path::Path;

/// Finishes `job` in the queue (`complete`, or `fail`, which queues the catch-up's retry after contention). A catch-up
/// that ran ok marks its hold (the job's root and folder) caught up; one that failed and will not be retried leaves it not caught up and owes it
/// again to the next `ensure` (`catch_up_owed`; the server spec, rule 56: the next build or sync on that index
/// starts the work again). The waiters of a job the queue retried move to the retry: each is counted on it, the
/// failed job is mapped to it (`retries`), and no outcome is kept for the failed job, so each waiter follows the retry
/// and answers with its outcome (`await_job_until`). Otherwise keeps the job and maintenance outcomes and build results
/// only for jobs with waiters. Returns diagnostic lines to log once the lock is released: a queue file that could not
/// be written, a catch-up that failed for good.
pub(crate) fn finish_job(state: &mut ServiceState, job: &QueuedJob, outcome: JobOutcome) -> Vec<String> {
    let mut notes = Vec::new();
    let retry = match &outcome {
        Ok(_) => {
            if let Err(e) = state.queue.complete(&job.id) {
                notes.push(format!("builder queue: {e}"));
            }
            None
        }
        Err(error) => state.queue.fail(&job.id, error).unwrap_or_else(|e| {
            notes.push(format!("builder queue: {e}"));
            None
        }),
    };
    if job.kind == JobKind::CatchUp && retry.is_none() {
        if let Some(hold) = state.holds.get_mut(&HoldKey::of(Path::new(&job.root), job.folder.as_deref())) {
            hold.caught_up = outcome.is_ok();
            hold.catch_up_owed = outcome.is_err();
        }
        if let Err(error) = &outcome {
            notes.push(format!("Catch-up sync failed for {}: {}", job.root, error.message()));
        }
    }
    let waiting = state.waiters.get(&job.id).copied();
    if let (Some(retry), Some(count)) = (retry, waiting) {
        *state.waiters.entry(retry.clone()).or_default() += count;
        state.retries.insert(job.id.clone(), retry);
    } else if waiting.is_some() {
        state.outcomes.insert(job.id.clone(), outcome);
    } else {
        state.maintenance.remove(&job.id);
        state.builds.remove(&job.id);
    }
    notes
}
