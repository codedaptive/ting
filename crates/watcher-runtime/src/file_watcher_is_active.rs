//! `FileWatcher::is_active`: whether changes are being watched now.

use std::sync::atomic::Ordering;

use super::FileWatcher;

impl FileWatcher {
    /// True while the watcher's thread runs and watching has not degraded. A degraded watcher is inactive; an
    /// inactive one is not necessarily degraded (it may have been stopped).
    pub fn is_active(&self) -> bool {
        self.shared.running.load(Ordering::SeqCst) && self.degraded_reason().is_none()
    }
}
