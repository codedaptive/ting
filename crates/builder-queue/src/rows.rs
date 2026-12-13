use crate::error::BuilderQueueError;
use crate::identity::next_stamp;
use crate::job::QueuedJob;
use crate::queue::BuilderQueue;
use crate::storage::builder_stream;
use crate::submission::coalesce_target;
use queuekit::{Job, JobId, ObservationStatus, QueueBackend, HLC};
use serde_json::Map;

impl BuilderQueue {
    /// Claim every waiting row of the builder stream and append each to the waiting list. QueueKit's
    /// `PersistenceKitBackend::drain_available_for_stream` takes a limit; the queue passes `usize::MAX`, so one
    /// claim takes every waiting row, ordered by stamp only. The Kit's claim has no priority order. The
    /// queue keeps the waiting list and its order itself (`pick_next`). A `Sync` that a waiting one of the same root
    /// and folder already covers is finished at once (`coalesce_target`), and a
    /// row whose payload is not a builder job is finished as blocked, so neither runs. The last stamp moves up to
    /// the newest one read, so a job written after a restart is stamped after the jobs read back. A claim that
    /// succeeds clears the `unclaimed` flag; one that fails leaves it set for the next lease to try again.
    pub(crate) fn intake(&mut self) -> Result<(), BuilderQueueError> {
        #[cfg(feature = "test-support")]
        if self.unclaimed && self.fail_submit_at == Some(self.submits) {
            self.fail_submit_at = None;
            return Err(BuilderQueueError::Kit("injected submit failure".into()));
        }
        let claimed = self.kit_call(|backend| backend.drain_available_for_stream(&builder_stream(), usize::MAX))?;
        for (row, _session) in claimed {
            let stamp = (row.submitted_at.physical_time, row.submitted_at.logical_count);
            self.last_stamp = self.last_stamp.max(stamp);
            match queued_job_from_kit(&row) {
                None => self.retire(&row.id.0, ObservationStatus::Blocked)?,
                Some(job) if coalesce_target(&self.waiting, job.kind, &job.root, job.folder.as_deref()).is_some() => {
                    self.retire(&job.id, ObservationStatus::Done)?
                }
                Some(job) => self.waiting.push(job),
            }
        }
        self.unclaimed = false;
        Ok(())
    }
}

/// The HLC node id the builder stamps with: one writer per file, so any fixed value orders correctly.
const BUILDER_NODE_ID: i32 = 1;

impl BuilderQueue {
    /// Write `job` under the next stamp and return its id. The row is in the file but not in the waiting list until
    /// a claim (`intake`) takes it, so the queue is flagged `unclaimed` until then.
    pub(crate) fn write(&mut self, job: QueuedJob) -> Result<String, BuilderQueueError> {
        self.last_stamp = next_stamp(self.last_stamp, self.clock.now_ms());
        let stamp =
            HLC { physical_time: self.last_stamp.0, logical_count: self.last_stamp.1, node_id: BUILDER_NODE_ID };
        let row = kit_job(&job, stamp)?;
        self.kit_call(|backend| backend.write(&row))?;
        self.unclaimed = true;
        #[cfg(feature = "test-support")]
        {
            self.submits += 1;
        }
        Ok(job.id)
    }
}

/// QueueKit's class labels: SYNC, COLD, then MAINTENANCE (lower runs first in the Kit's spec). QueueKit's claim
/// orders by stamp alone and the queue orders jobs itself (`pick_next`), so these only label the rows.
const SYNC_PRIORITY: i64 = 10;
const COLD_PRIORITY: i64 = 50;
const MAINTENANCE_PRIORITY: i64 = 90;

/// `job` as the Kit stores it: its id, the builder stream, `stamp` as the submission time (the claim's order),
/// and the job as JSON for the payload. A job that cannot be written as JSON is a `Kit` error (serde_json gives
/// none for a `QueuedJob`'s strings, numbers and kind, but the call can fail in general).
pub(crate) fn kit_job(job: &QueuedJob, stamp: HLC) -> Result<Job, BuilderQueueError> {
    let payload = serde_json::to_vec(job).map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    Ok(Job {
        id: JobId(job.id.clone()),
        stream_id: builder_stream(),
        submitted_at: stamp,
        priority: match job.kind {
            kind if kind.is_maintenance() => MAINTENANCE_PRIORITY,
            kind if kind.is_cold() => COLD_PRIORITY,
            _ => SYNC_PRIORITY,
        },
        payload,
        extensions: Map::new(),
    })
}

/// The builder job `job`'s payload holds, with the Kit's id; None when the payload is not one (a row some other
/// writer put in the file, or one a later Tessera wrote with a kind this one does not know).
pub(crate) fn queued_job_from_kit(job: &Job) -> Option<QueuedJob> {
    let mut queued: QueuedJob = serde_json::from_slice(&job.payload).ok()?;
    queued.id = job.id.0.clone();
    Some(queued)
}
