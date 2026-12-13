//! Recover the last complete record, tolerating a damaged tail or absent log.

use super::{WindowRecord, MAINTENANCE_RECORD_FILE};
use std::path::Path;

/// Returns the last parseable log line, or `None` if none exists or the file cannot be read.
pub fn last_window_record(state_dir: &Path) -> Option<WindowRecord> {
    std::fs::read_to_string(state_dir.join(MAINTENANCE_RECORD_FILE))
        .ok()?
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
}
