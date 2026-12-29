use super::builder_queue_admit::builder_queue_admit;
use super::{BuilderQueue, BuilderQueueError, QueuedJob};

impl BuilderQueue {
    pub(super) fn submit(&mut self, job: QueuedJob) -> Result<String, BuilderQueueError> {
        builder_queue_admit(&job, self.depth.as_ref())?;
        let id = self.write(job)?;
        self.intake()?;
        Ok(self.absorbed_by.remove(&id).unwrap_or(id))
    }
}
