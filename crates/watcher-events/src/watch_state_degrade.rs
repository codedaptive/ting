//! `WatchState::degrade`: give up live watching for good.

use super::watch_state::WatchState;

impl WatchState {
    /// The fork's `degrade`: records `reason`, warns once on stderr, calls `on_degraded` once, and closes every
    /// stream; the worker loop then exits. Idempotent. Pending changes are dropped: the reason tells the user to run
    /// `<program> sync` (`PROGRAM_NAME`), which reconciles everything.
    pub(super) fn degrade(&mut self, reason: &str) {
        {
            let mut degraded = self.shared.degraded.lock().unwrap_or_else(|e| e.into_inner());
            if degraded.is_some() {
                return;
            }
            *degraded = Some(reason.to_string());
        }
        eprintln!("[Ting] File watcher disabled ({}): {reason}", self.root.display());
        if let Some(on_degraded) = &self.on_degraded {
            on_degraded(reason);
        }
        self.stopped = true;
        self.watcher = None;
        self.watched.clear();
        self.gone_checks.clear();
        self.flush_at = None;
        self.tree_refresh_at = None;
    }
}
