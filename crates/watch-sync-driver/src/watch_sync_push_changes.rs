//! `WatchSync::push_changes`: feed the real driver without waiting for OS file events.

use super::driver_message::DriverMessage;
use super::WatchSync;
use index_time::epoch_ms;
use watcher_bursts::ChangeSet;

impl WatchSync {
    /// Test seam: marks every named path seen, then queues `changes` as the watcher would, keeping the driver's
    /// pending files, sync, retry and degrade paths real. Available with `test-support`;
    /// a stopped driver ignores the changes.
    pub fn push_changes(&self, changes: ChangeSet) {
        {
            let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
            for path in changes.added.iter().chain(&changes.changed).chain(&changes.removed) {
                state.see(path, epoch_ms(std::time::SystemTime::now()));
            }
        }
        let _ = self.shared.messages.send(DriverMessage::Changes(changes));
    }
}
