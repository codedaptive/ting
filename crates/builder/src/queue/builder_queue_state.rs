use super::{BuilderQueue, QueueState};

impl BuilderQueue {
    pub fn state(&self) -> QueueState {
        let mut waiting = self.waiting.clone();
        waiting.sort_by_key(|job| job.kind.is_maintenance());
        QueueState { running: self.running.clone(), waiting }
    }
}
