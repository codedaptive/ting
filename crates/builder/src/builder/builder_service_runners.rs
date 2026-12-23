use super::BuilderService;
use crate::{Lane, Runner};

impl BuilderService {
    pub fn runners(&self) -> Vec<Runner> {
        let mut runners: Vec<_> = self.shared.lock().live_runners.iter().cloned().collect();
        runners.sort_by(|a, b| {
            (&a.repo, a.lane == Lane::Overlay, &a.root, &a.folder)
                .cmp(&(&b.repo, b.lane == Lane::Overlay, &b.root, &b.folder))
        });
        runners
    }
}
