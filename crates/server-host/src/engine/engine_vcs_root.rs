use super::Engine;
use std::path::{Path, PathBuf};

impl Engine {
    pub(crate) fn vcs_root(&self, path: &Path) -> Option<PathBuf> {
        (self.vcs_root)(path)
    }
}
