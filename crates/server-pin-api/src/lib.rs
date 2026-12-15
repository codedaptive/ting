//! What the pinned opener needs from the engine (fork 4fdda779 pinned-open.ts:37-56).

use std::path::{Path, PathBuf};

/// What the opener needs from the engine's open path, and where it logs.
pub trait PinnedOpenerDeps: Send + Sync {
    /// True when `root` is open AND held: the engine has it open and the builder reports a hold on it. Open alone
    /// is not enough: if the first `ensure` answered none (the builder not up in time, an IPC failure) the engine
    /// still opens the root read-only while the builder records no hold, so the root would be open but never
    /// watched or synced. A root that is not both gets `open` again, which re-asks the builder. The builder's
    /// report is its last push, so between a successful ensure and the first push it can be missing: the cost is
    /// one more idempotent ensure on the next pass.
    fn is_open(&self, root: &Path) -> bool;
    /// Opens `root` the way a tool call that names it would, with no call; Err carries the reason it could not.
    fn open(&self, root: &Path) -> Result<(), String>;
    /// Give the reason to skip a missing directory, non-directory or absent index.
    fn unopenable_reason(&self, root: &Path) -> Option<&'static str>;
    /// One log line, without a trailing newline.
    fn log(&self, line: &str);
    /// The roots of the pinned projects, in the order they are opened (the server's is
    /// `pinned_roots_from_registry`). Err pins nothing, as an unreadable registry does.
    fn list_pinned(&self) -> Result<Vec<PathBuf>, String>;
}

#[cfg(feature = "contracts")]
pub mod contracts;
