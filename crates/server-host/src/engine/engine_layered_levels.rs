use super::Engine;
use std::path::Path;

impl Engine {
    pub(crate) fn layered_levels(&self, path: &Path) -> usize {
        (self.layered_levels)(path)
    }
}
