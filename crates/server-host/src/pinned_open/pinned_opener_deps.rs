use super::PinnedOpenFailure;
use std::path::{Path, PathBuf};

pub trait PinnedOpenerDeps: Send + Sync {
    fn is_open(&self, root: &Path) -> bool;
    fn is_held(&self, root: &Path) -> bool;
    fn open(&self, root: &Path) -> Result<(), PinnedOpenFailure>;
    fn log(&self, line: &str);
    fn list_pinned(&self) -> Result<Vec<PathBuf>, String>;
}
