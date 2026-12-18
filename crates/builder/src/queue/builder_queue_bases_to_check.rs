use std::collections::HashSet;

use super::{BuilderQueue, JobKind, Runner};

impl BuilderQueue {
    pub(crate) fn bases_to_check(&self, runner: &Runner) -> HashSet<(String, Option<String>)> {
        self.waiting.iter()
            .filter(|job| self.runners.get(&job.id) == Some(runner))
            .filter_map(|job| Some((self.bases.get(&job.id)?.clone(), job.folder.clone())))
            .filter(|(root, folder)| self.running.iter().chain(&self.waiting).any(|other| {
                matches!(other.kind, JobKind::ColdBuild | JobKind::Seed)
                    && other.folder == *folder && other.root == *root
            }))
            .collect()
    }
}
