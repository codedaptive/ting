//! One row of the open-project table.

use tool_protocol::ProjectHandle;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A project the table holds: its canonical root and data folder (together the row's key), its handle, when a
/// call last opened it, and whether the pin check called it pinned.
pub(super) struct OpenProject {
    pub(super) root: PathBuf,
    /// The data folder the index was opened from: None for the server's own (`index_dir(root)`, from the
    /// process's `CCTING_DIR`), Some(name) for another folder name (`folder_key`).
    pub(super) folder: Option<String>,
    pub(super) handle: Arc<dyn ProjectHandle>,
    pub(super) used_at: Instant,
    /// The pin check's answer the last time `close_idle` asked it about this root since the row was last used;
    /// false until then. `next_due` reads it, so the idle closer does not wake for a row it was told to keep.
    pub(super) pinned: bool,
}

impl OpenProject {
    /// Whether this row has gone unused for `idle` as of `now` and no call holds its handle beyond the table:
    /// the rows `close_idle` may close and the pin check is asked about.
    pub(super) fn is_idle_and_unused(&self, now: Instant, idle: Duration) -> bool {
        now.saturating_duration_since(self.used_at) >= idle && Arc::strong_count(&self.handle) == 1
    }
}
