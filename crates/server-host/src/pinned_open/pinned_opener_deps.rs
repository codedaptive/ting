//! What the pinned opener needs from the engine (fork 4fdda779 pinned-open.ts:37-56).

use std::path::{Path, PathBuf};

/// What the opener needs from the engine's open path, and where it logs.
pub trait PinnedOpenerDeps: Send + Sync {
    fn is_open(&self, root: &Path) -> bool;
    /// Opens `root` the way a tool call that names it would, with no call; Err carries the reason it could not.
    fn open(&self, root: &Path) -> Result<(), String>;
    /// One log line, without a trailing newline.
    fn log(&self, line: &str);
    /// The roots of the pinned projects, in the order they are opened (the server's is
    /// `pinned_roots_from_registry`). Err pins nothing, as an unreadable registry does.
    fn list_pinned(&self) -> Result<Vec<PathBuf>, String>;
}
