use queuekit::ObservationStatus;

use super::builder_queue_admit::builder_queue_admit;
use super::new_job_id::new_job_id;
use super::retry_after::retry_after;
use super::{BuilderQueue, BuilderQueueError, QueuedJob};
use ::watch_sync::WatchSyncError;

impl BuilderQueue {
    pub fn fail(&mut self, id: &str, error: &WatchSyncError) -> Result<Option<String>, BuilderQueueError> {
        let job = self.take_running(id)?;
        let Some(wait) = (if self.closed { None } else { retry_after(&job, error) })
            .filter(|_| builder_queue_admit(&job, self.depth.as_ref()).is_ok())
        else {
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
        let _ = self.intake();
        let _ = self.retire(&job.id, ObservationStatus::Blocked);
        Ok(Some(self.absorbed_by.remove(&retry).unwrap_or(retry)))
    }
}
