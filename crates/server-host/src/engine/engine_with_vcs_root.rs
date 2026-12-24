use super::Engine;
use std::path::{Path, PathBuf};
use std::sync::Arc;

impl Engine {
    pub fn with_vcs_root(mut self, root: Arc<dyn Fn(&Path) -> Option<PathBuf> + Send + Sync>) -> Self {
        self.vcs_root = root;
        self
    }
}
