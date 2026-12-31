use super::BuilderQueue;

impl BuilderQueue {
    pub fn graph_branches(&self, id: &str) -> Vec<String> {
        let own = self.waiting.iter().chain(&self.running).find(|job| job.id == id).and_then(|job| job.graph.as_ref());
        let mut branches: Vec<String> = own
            .map(|target| target.branch.clone())
            .into_iter()
            .chain(self.joined_branches.get(id).into_iter().flatten().cloned())
            .collect();
        branches.sort();
        branches.dedup();
        branches
    }
}
