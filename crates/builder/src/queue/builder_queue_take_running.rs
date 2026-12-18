use super::{BuilderQueue, BuilderQueueError, QueuedJob};

impl BuilderQueue {

    pub(super) fn take_running(&mut self, id: &str) -> Result<QueuedJob, BuilderQueueError> {
        let index = self.running.iter().position(|job| job.id == id)
            .ok_or_else(|| BuilderQueueError::NotRunning { id: id.to_string() })?;
        self.bases.remove(id);
        self.runners.remove(id);
        Ok(self.running.remove(index))
    }
}
