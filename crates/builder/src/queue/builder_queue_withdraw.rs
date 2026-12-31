use queuekit::ObservationStatus;

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    pub(crate) fn withdraw(&mut self, id: &str) -> Result<(), BuilderQueueError> {
        let Some(index) = self.waiting.iter().position(|job| job.id == id) else {
            return Ok(());
        };
        self.waiting.remove(index);
        self.runners.remove(id);
        self.queued_at.remove(id);
        self.asked.remove(id);
        self.drop_graph_need(id);
        self.retire(id, ObservationStatus::Blocked)
    }
}
