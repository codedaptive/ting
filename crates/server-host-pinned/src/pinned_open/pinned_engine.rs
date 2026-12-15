//! The machine server's engine as the pinned opener sees it (fork 4fdda779 engine.ts:164-185).

use server_host_session::engine::Engine;
use super::pinned_roots_from_registry;
use server_pin_api::PinnedOpenerDeps;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The pinned opener's dependencies over one engine (`PinnedOpenerDeps`): its open path, its log, and the
/// registry under `state_dir` that lists the pinned roots.
pub struct PinnedEngine {
    pub engine: Arc<Engine>,
    pub state_dir: PathBuf,
}

impl PinnedOpenerDeps for PinnedEngine {
    fn unopenable_reason(&self, root: &Path) -> Option<&'static str> {
        super::unopenable_reason::unopenable_reason(root)
    }

    fn is_open(&self, root: &Path) -> bool {
        self.engine.is_pinned_open(root)
    }

    fn open(&self, root: &Path) -> Result<(), String> {
        self.engine.open_pinned(root)
    }

    /// One line on stderr, which is the detached server's `server.log`. A line that cannot be written is dropped:
    /// the opener goes on either way.
    fn log(&self, line: &str) {
        let _ = writeln!(std::io::stderr(), "{line}");
    }

    fn list_pinned(&self) -> Result<Vec<PathBuf>, String> {
        Ok(pinned_roots_from_registry(&self.state_dir))
    }
}
