use super::{BuilderQueue, Lane};

impl BuilderQueue {
    pub(crate) fn on_overlay(&self, id: &str) -> bool {
        self.runners.get(id).is_some_and(|runner| runner.lane == Lane::Overlay)
    }
}
