use std::collections::HashSet;

use super::{BuilderQueue, Runner};

impl BuilderQueue {
    pub(crate) fn bases_to_check(&self, runner: &Runner) -> HashSet<(String, Option<String>)> {
        self.waiting_layers(runner)
            .into_iter()
            .filter_map(|(_, base, folder)| Some((base?, folder)))
            .collect()
    }
}
