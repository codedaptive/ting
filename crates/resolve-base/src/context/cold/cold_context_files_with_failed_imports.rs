use super::ColdContext;
use std::collections::BTreeSet;

impl ColdContext {
    pub(super) fn cold_files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        let mut files = BTreeSet::new();
        for tail in tails {
            files.extend(self.failed_import_files.get(*tail).into_iter().flatten().cloned());
        }
        files.into_iter().collect()
    }
}
