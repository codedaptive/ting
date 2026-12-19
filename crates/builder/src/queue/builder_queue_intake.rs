use queuekit::{ObservationStatus, QueueBackend};

use super::builder_stream::builder_stream;
use super::coalesce_target::coalesce_target;
use super::queued_job_from_kit::queued_job_from_kit;
use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    pub(super) fn intake(&mut self) -> Result<(), BuilderQueueError> {
        #[cfg(test)]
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
                Some(job) => {
                    self.queued_at.insert(job.id.clone(), stamp);
                    self.waiting.push(job);
                }
            }
        }
        self.unclaimed = false;
        self.order_asked();
        Ok(())
    }
}
