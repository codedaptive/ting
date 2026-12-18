use super::pinned_engine::PinnedEngine;
use crate::pinned_open::{pinned_roots_from_registry, PinnedOpenerDeps};
use std::io::Write;
use std::path::{Path, PathBuf};

impl PinnedOpenerDeps for PinnedEngine {
    fn is_open(&self, root: &Path) -> bool {
        self.engine.is_pinned_open(root)
    }

    fn is_held(&self, root: &Path) -> bool {
        self.engine.builder.as_ref().is_some_and(|b| b.freshness(root).is_some())
    }

    fn open(&self, root: &Path) -> Result<(), String> {
        self.engine.open_pinned(root)
    }

    fn log(&self, line: &str) {
        let _ = writeln!(std::io::stderr(), "{line}");
    }

    fn list_pinned(&self) -> Result<Vec<PathBuf>, String> {
        Ok(pinned_roots_from_registry(&self.state_dir))
    }
}
