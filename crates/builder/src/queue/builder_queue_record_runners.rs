use super::{BuilderQueue, Runner};

impl BuilderQueue {
    pub(crate) fn record_runners(&mut self, jobs: Vec<(String, String, Runner)>) {
        let waiting: std::collections::HashSet<_> = self.waiting.iter().map(|job| &job.id).collect();
        for (id, root, runner) in jobs {
            if !waiting.contains(&id) {
                continue;
            }
            self.repos.insert(root, runner.repo.clone());
            self.runners.insert(id, runner);
        }
        self.order_asked();
    }
}
