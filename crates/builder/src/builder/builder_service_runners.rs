use super::BuilderService;
use crate::{Lane, Runner};

impl BuilderService {
    pub fn runners(&self) -> Vec<Runner> {
        let mut runners: Vec<_> = self.shared.lock().live_runners.iter().cloned().collect();
        runners.sort_by(|a, b| {
            a.repo.cmp(&b.repo).then_with(|| (a.lane == Lane::Overlay).cmp(&(b.lane == Lane::Overlay)))
        });
        runners
    }
}
