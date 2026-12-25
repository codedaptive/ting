use super::{BuilderQueue, JobKind, Lane, Runner};

impl BuilderQueue {
    pub(crate) fn waiting_layers(&self, runner: &Runner) -> Vec<(String, Option<String>, Option<String>)> {
        if runner.lane != Lane::Overlay {
            return Vec::new();
        }
        self.waiting
            .iter()
            .filter(|job| {
                self.runners.get(&job.id) == Some(runner)
                    && matches!(job.kind, JobKind::Open | JobKind::ColdBuild)
            })
            .map(|job| (job.root.clone(), self.bases.get(&job.id).cloned(), job.folder.clone()))
            .collect()
    }
}
