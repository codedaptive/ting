use super::{BuilderQueue, Runner};

impl BuilderQueue {
    pub(crate) fn record_runners(&mut self, jobs: Vec<(String, String, Runner, Option<String>)>) {
        for (id, root, runner, base) in jobs {
            self.repos.insert(root, runner.repo.clone());
            if let Some(base) = base {
                self.bases.insert(id.clone(), base);
            }
            self.runners.insert(id, runner);
        }
    }
}
