use super::{BuilderQueue, GraphKey};

impl BuilderQueue {
    pub fn graph_job(&self, key: &GraphKey) -> Option<String> {
        self.waiting
            .iter()
            .chain(&self.running)
            .find(|job| job.graph.as_ref().is_some_and(|target| &target.key() == key))
            .map(|job| job.id.clone())
    }
}
