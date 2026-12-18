use super::{BuilderQueue, Runner};

impl BuilderQueue {
    pub(crate) fn has_runner(&self, runner: &Runner) -> bool {
        self.runners.values().any(|other| other == runner)
    }
}
