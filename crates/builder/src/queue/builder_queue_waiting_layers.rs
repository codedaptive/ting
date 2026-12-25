use super::{BuilderQueue, JobKind, Runner};

impl BuilderQueue {
    pub(crate) fn waiting_layers(&self, runner: &Runner) -> Vec<(String, String, Option<String>)> {
        self.waiting.iter()
            .filter(|job| {
                self.runners.get(&job.id) == Some(runner)
                    && matches!(job.kind, JobKind::Open | JobKind::ColdBuild)
            })
            .filter_map(|job| Some((job.root.clone(), self.bases.get(&job.id)?.clone(), job.folder.clone())))
            .collect()
    }
}
