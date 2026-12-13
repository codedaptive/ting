//! `MaintenanceWindow::poll`: run due work and record it only if stop has not won the state lock.

use super::window_should_run::QUIET;
use super::{append_window_record, window_should_run, MaintenanceWindow, WindowRecord};

impl MaintenanceWindow {
    /// Runs a due window once and returns its record even if writing fails. Returns `None` when
    /// stopped, already running, deferred, not due, or the builder has no maintenance seam.
    pub fn poll(&self) -> Option<WindowRecord> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let started_at = (self.clock)();
        if state.stopped || state.running || started_at < state.not_before
            || !window_should_run(state.last_finish, self.started_at, self.last_call.at(), started_at)
        {
            return None;
        }
        state.running = true;
        drop(state);
        let answer = self.builder.run_maintenance();
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.running = false;
        if state.stopped {
            return None;
        }
        let Some(answer) = answer else {
            // An absent seam leaves the window due, but must not turn the timer into a retry loop.
            state.not_before = (self.clock)().saturating_add(QUIET);
            return None;
        };
        let (steps, error) = match answer {
            Ok(report) => (report.steps, None),
            Err(error) => (Vec::new(), Some(error.message().to_string())),
        };
        let record = WindowRecord { started_at, finished_at: (self.clock)(), steps, error };
        // Keep the lock through the write so stop cannot return between the stop check and recording.
        let _ = append_window_record(&self.state_dir, &record);
        state.last_finish = Some(record.finished_at);
        Some(record)
    }
}
