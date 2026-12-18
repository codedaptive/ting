use std::collections::HashSet;

use super::{BuilderQueue, Runner};

impl BuilderQueue {
    pub(crate) fn bases_to_check(&self, runner: &Runner) -> HashSet<(String, Option<String>)> {
        self.waiting_layers(runner, |_| false).into_iter().map(|(_, base, folder)| (base, folder)).collect()
    }
}
