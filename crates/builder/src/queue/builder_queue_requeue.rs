use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    pub(crate) fn requeue(&mut self, id: &str) -> Result<(), BuilderQueueError> {
        let runner = self.runners.get(id).cloned();
        let base = self.bases.get(id).cloned();
        let job = self.take_running(id)?;
        if let Some(runner) = runner {
            self.runners.insert(id.to_owned(), runner);
        }
        if let Some(base) = base {
            self.bases.insert(id.to_owned(), base);
        }
        self.waiting.insert(0, job);
        Ok(())
    }
}
