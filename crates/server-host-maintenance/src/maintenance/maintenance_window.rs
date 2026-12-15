//! Scheduling and recording state for one server's maintenance windows.

use super::window_state::WindowState;
use super::{LastCall, MaintenanceClock};
use builder_protocol::MaintenanceReport;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};

/// The builder runs outside the state lock, allowing stop to abandon a blocked RPC without a record.
pub struct MaintenanceWindow {
    pub(super) state_dir: PathBuf,
    pub(super) run: Box<dyn Fn() -> Option<Result<MaintenanceReport, String>> + Send + Sync>,
    pub(super) clock: MaintenanceClock,
    pub(super) last_call: Arc<LastCall>,
    pub(super) started_at: u64,
    pub(super) state: Mutex<WindowState>,
    pub(super) changed: Condvar,
}
