use super::{BuilderQueue, BuilderQueueError};
use queuekit::ObservationStatus;

impl BuilderQueue {
    pub(crate) fn cancel_waiting(&mut self, id: &str) -> Result<(), BuilderQueueError> {
        self.waiting.retain(|job| job.id != id);
        if self.asked.remove(id) {
            self.persist_asked(id);
        }
        self.bases.remove(id);
        self.runners.remove(id);
        self.retire(id, ObservationStatus::Done)
    }
}
