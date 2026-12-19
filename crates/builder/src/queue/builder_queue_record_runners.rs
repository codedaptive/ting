use super::{BuilderQueue, Runner};

impl BuilderQueue {
    pub(crate) fn record_runners(&mut self, jobs: Vec<(String, String, Runner, Option<String>)>) {
        let waiting: std::collections::HashSet<_> = self.waiting.iter().map(|job| &job.id).collect();
        for (id, root, runner, base) in jobs {
            if !waiting.contains(&id) {
                continue;
            }
            self.repos.insert(root, runner.repo.clone());
            if let Some(base) = base {
                self.bases.insert(id.clone(), base);
            }
            self.runners.insert(id, runner);
        }
        self.order_asked();
    }
}
