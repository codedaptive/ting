use super::BuilderQueue;

impl BuilderQueue {
    pub(super) fn pending_classification(&self) -> Vec<(String, String, Option<String>, Option<String>)> {
        self.waiting.iter()
            .filter(|job| !self.runners.contains_key(&job.id))
            .map(|job| (job.id.clone(), job.root.clone(), job.folder.clone(), self.repo_of(&job.root).map(str::to_owned)))
            .collect()
    }
}
