//! `MaintenanceWindow::next_check_in`: wake at the next scheduling boundary, not a polling interval.

use super::window_should_run::{CAP, DAY, QUIET};
use super::MaintenanceWindow;

impl MaintenanceWindow {
    /// Returns milliseconds until the next scheduling boundary, or `None` after stop. Client activity
    /// can only move a quiet deadline later, so it need not wake a waiting timer.
    pub fn next_check_in(&self) -> Option<u64> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.stopped {
            return None;
        }
        let now = (self.clock)();
        let due_at = state.last_finish.map_or(self.started_at, |finish| finish.saturating_add(DAY));
        let cap = state.last_finish.map_or_else(|| self.started_at.saturating_add(DAY), |finish| finish.saturating_add(CAP));
        let next = if now < due_at {
            due_at
        } else {
            self.last_call.at().saturating_add(QUIET).min(cap)
        };
        Some(next.max(state.not_before).saturating_sub(now))
    }
}
