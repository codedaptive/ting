use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::{BuilderQueue, BuilderQueueError, QueuedJob, JOB_STARTS};

impl BuilderQueue {

    pub(super) fn take_running(&mut self, id: &str) -> Result<QueuedJob, BuilderQueueError> {
        let index = self.running.iter().position(|job| job.id == id)
            .ok_or_else(|| BuilderQueueError::NotRunning { id: id.to_string() })?;
        let _ = self.starts.delete(
            JOB_STARTS,
            &StoragePredicate::Eq(Column::new(JOB_STARTS, "id"), TypedValue::Text(id.into())),
        );
        self.bases.remove(id);
        self.runners.remove(id);
        Ok(self.running.remove(index))
    }
}
