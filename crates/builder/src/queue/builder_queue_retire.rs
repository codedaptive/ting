use queuekit::{JobId, ObservationStatus, QueueBackend};

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    pub(super) fn retire(&mut self, id: &str, status: ObservationStatus) -> Result<(), BuilderQueueError> {
        self.absorbed_by.retain(|_, target| target != id);
        let mut result = Ok(());
        self.joined_branches.remove(id);
        let joined = self.joined.remove(id).unwrap_or_default();
        for row in joined.into_iter().chain(std::iter::once(id.to_owned())) {
            result = result.and(self.kit_call(|backend| backend.complete(&JobId(row), status, Vec::new())));
        }
        result
    }
}
