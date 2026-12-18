use super::{BuilderQueue, QueuedJob, Runner};

impl BuilderQueue {
    pub fn lease(&mut self, runner: Runner) -> Option<QueuedJob> {
        self.lease_beside(runner, |_| false)
    }
}
