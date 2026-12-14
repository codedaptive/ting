//! `WatchSync::rearm_after_lock_contention`: bring auto-sync back after another writer let go.

use super::driver_message::DriverMessage;
use super::start_watcher::start_watcher;
use super::WatchSync;
use watcher_events::WatchStartError;

impl WatchSync {
    /// The fork's `rearmAfterLockContention`, called when a caller next uses the graph: restarts a watcher that
    /// degraded because of lock contention and owes a full catch-up sync, keeping the degrade reason (the
    /// whole-index stale banner) until it commits. False, with nothing done, when auto-sync did not degrade that
    /// way (or the handle was stopped), or when a re-arm was tried in the last 30 s on the options' `rearm_clock`
    /// (so many sessions cannot hammer a long-lived writer). Resource exhaustion and repeated sync failures are
    /// never re-armed.
    ///
    /// False too when the watcher will not start again. A start that degrades (watch resources exhausted) replaces
    /// the reason with its own and ends the re-arms, as the fork's; one refused otherwise (the policy, the folder)
    /// keeps the contention reason, so a later call may try again.
    pub fn rearm_after_lock_contention(&self) -> bool {
        if !self.shared.state.lock().unwrap_or_else(|e| e.into_inner()).rearm((self.shared.options.rearm_clock)()) {
            return false;
        }
        let watcher = match start_watcher(&self.shared) {
            Ok(watcher) => watcher,
            Err(WatchStartError::Degraded(reason)) => {
                self.shared.state.lock().unwrap_or_else(|e| e.into_inner()).degrade(reason, false);
                return false;
            }
            Err(_) => return false,
        };
        let previous = self.shared.watcher.lock().unwrap_or_else(|e| e.into_inner()).replace(watcher);
        drop(previous);
        self.shared.state.lock().unwrap_or_else(|e| e.into_inner()).rearmed();
        let _ = self.shared.messages.send(DriverMessage::Wake);
        true
    }
}
