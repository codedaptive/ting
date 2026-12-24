use super::Engine;
use std::path::Path;

impl Engine {
    pub(crate) fn lineage_over(&self, path: &Path) -> Option<usize> {
        self.lineage_over.as_ref()?(path)
    }
}
