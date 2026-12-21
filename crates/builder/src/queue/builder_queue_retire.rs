use queuekit::{JobId, ObservationStatus, QueueBackend};

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    pub(super) fn retire(&mut self, id: &str, status: ObservationStatus) -> Result<(), BuilderQueueError> {
        self.absorbed_by.retain(|_, target| target != id);
        for row in self.joined.remove(id).into_iter().flatten() {
            self.kit_call(|backend| backend.complete(&JobId(row), status.clone(), Vec::new()))?;
        }
        self.kit_call(|backend| backend.complete(&JobId(id.to_owned()), status, Vec::new()))
    }
}
