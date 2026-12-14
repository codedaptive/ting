use crate::error::BuilderQueueError;
use crate::identity::new_job_id;
use crate::job::{JobKind, QueuedJob};
use crate::queue::BuilderQueue;
use queuekit::{JobId, ObservationStatus, QueueBackend};
use std::time::Duration;
use watch_sync_schedule::retry_delay;
use watch_sync_errors::WatchSyncError;

impl BuilderQueue {
    /// Finish the running job `id`; the next `lease` may start another. `NotRunning` when `id` is not the running
    /// job. When the queue file cannot be written the job still stops running here and the error is returned; its
    /// row stays claimed, so the next builder to open the file runs it again.
    pub fn complete(&mut self, id: &str) -> Result<(), BuilderQueueError> {
        let job = self.take_running(id)?;
        self.retire(&job.id, ObservationStatus::Done)
    }
}

impl BuilderQueue {
    /// Finish the running job `id`, which failed with `error`, and return the id of its retry when the fork's rule
    /// gives one (`retry_after`: a catch-up that met another writer's lock, after a doubling backoff). The retry
    /// is a new job at the back of its class, one attempt up, not leased before its backoff has passed; it is
    /// written before the failed one is finished, so a builder dying between the two leaves both, never neither.
    /// Once the retry is written its id is returned whatever follows: a claim that fails leaves it unclaimed for
    /// the next lease, and an error finishing the failed row is not returned, since the retry runs either way. An
    /// error writing the retry is returned. No retry after close. `NotRunning` when `id` is not the running job.
    pub fn fail(&mut self, id: &str, error: &WatchSyncError) -> Result<Option<String>, BuilderQueueError> {
        let job = self.take_running(id)?;
        let Some(wait) = (if self.closed { None } else { retry_after(&job, error) }) else {
            self.retire(&job.id, ObservationStatus::Blocked)?;
            return Ok(None);
        };
        let not_before_ms = self.clock.now_ms().saturating_add(wait.as_millis() as u64);
        let retry = self.write(QueuedJob {
            id: new_job_id(&job.root),
            attempt: job.attempt.saturating_add(1),
            not_before_ms,
            ..job.clone()
        })?;
        // Neither error is returned: the retry is in the file and runs, and the caller must follow it.
        let _ = self.intake();
        let _ = self.retire(&job.id, ObservationStatus::Blocked);
        Ok(Some(retry))
    }
}

impl BuilderQueue {
    /// The running job when its id is `id`; nothing runs after. `NotRunning` (and the running job is kept) when `id`
    /// is not the running job.
    pub(crate) fn take_running(&mut self, id: &str) -> Result<QueuedJob, BuilderQueueError> {
        match self.running.take() {
            Some(job) if job.id == id => Ok(job),
            other => {
                self.running = other;
                Err(BuilderQueueError::NotRunning { id: id.to_string() })
            }
        }
    }
}

impl BuilderQueue {
    /// Mark the claimed row `id` finished with `status`, so no builder runs it again. The status is the caller's:
    /// `Done` for a job that ran or was coalesced, `Blocked` for one that failed or could not be read.
    pub(crate) fn retire(&mut self, id: &str, status: ObservationStatus) -> Result<(), BuilderQueueError> {
        let id = JobId(id.to_string());
        self.kit_call(|backend| backend.complete(&id, status, Vec::new()))
    }
}

/// The first wait of the fork's catch-up retry (`queueCatchUp` in `holder.ts`): 1 s, doubling per attempt.
const CATCH_UP_RETRY_BASE: Duration = Duration::from_secs(1);

/// The fork's rule: a `CatchUp` that failed because another writer holds the index (a CLI index run holds the
/// lock for a while) is retried after `1 s · 2^attempt`, capped at 30 s, with no limit on attempts, so the
/// retries back off rather than hammer the lock. Any other failure, and any other kind, is final: the watcher's
/// and the callers' own syncs pick up what it missed.
pub(crate) fn retry_after(job: &QueuedJob, error: &WatchSyncError) -> Option<Duration> {
    let contended = matches!(error, WatchSyncError::LockUnavailable(_));
    (job.kind == JobKind::CatchUp && contended).then(|| retry_delay(CATCH_UP_RETRY_BASE, job.attempt.saturating_add(1)))
}
