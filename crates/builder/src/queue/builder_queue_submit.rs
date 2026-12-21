use super::{BuilderQueue, BuilderQueueError, QueuedJob};

impl BuilderQueue {
    pub(super) fn submit(&mut self, job: QueuedJob) -> Result<String, BuilderQueueError> {
        let id = self.write(job)?;
        self.intake()?;
        Ok(self.absorbed_by.remove(&id).unwrap_or(id))
    }
}
