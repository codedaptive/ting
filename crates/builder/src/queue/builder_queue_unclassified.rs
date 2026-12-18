use super::BuilderQueue;

impl BuilderQueue {
    pub(crate) fn unclassified(&mut self) -> Vec<(String, String, Option<String>)> {
        if self.unclaimed && !self.closed {
            let _ = self.intake();
        }
        self.waiting.iter()
            .filter(|job| !self.runners.contains_key(&job.id))
            .map(|job| (job.id.clone(), job.root.clone(), self.repos.get(&job.root).cloned()))
            .collect()
    }
}
