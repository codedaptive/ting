use super::BuilderQueue;

impl BuilderQueue {
    pub(crate) fn unclassified(&mut self) -> Vec<(String, String, Option<String>, Option<String>)> {
        if self.unclaimed && !self.closed {
            let _ = self.intake();
        }
        self.pending_classification()
    }
}
