//! `MaintenanceWindow::new`: recover the last finish and capture this server's start.

use super::window_state::WindowState;
use super::{last_window_record, LastCall, MaintenanceClock, MaintenanceWindow};
use builder_protocol::MaintenanceReport;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};

impl MaintenanceWindow {
    /// Captures the current start time and recovers the last parseable record's finish, if any.
    pub fn new(
        state_dir: &Path,
        run: impl Fn() -> Option<Result<MaintenanceReport, String>> + Send + Sync + 'static,
        clock: MaintenanceClock,
        last_call: Arc<LastCall>,
    ) -> MaintenanceWindow {
        MaintenanceWindow {
            state_dir: state_dir.to_path_buf(),
            run: Box::new(run),
            started_at: clock(),
            clock,
            last_call,
            state: Mutex::new(WindowState {
                stopped: false,
                running: false,
                last_finish: last_window_record(state_dir).map(|record| record.finished_at),
                not_before: 0,
            }),
            changed: Condvar::new(),
        }
    }
}
