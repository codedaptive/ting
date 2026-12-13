//! `FileWatcher::degraded_reason`: why live watching stopped for good, if it did.

use super::FileWatcher;

impl FileWatcher {
    /// The fork's `getDegradedReason`: the actionable text `on_degraded` was given, or `None` while healthy (or
    /// merely stopped). Hosts use it to tell the user the index no longer follows edits.
    pub fn degraded_reason(&self) -> Option<String> {
        self.shared.degraded.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
