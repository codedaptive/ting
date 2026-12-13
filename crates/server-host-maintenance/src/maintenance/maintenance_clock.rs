//! The injectable wall clock used for maintenance decisions and records.

use std::sync::Arc;

/// Milliseconds since the Unix epoch, so a sleeping machine catches up when it wakes.
pub type MaintenanceClock = Arc<dyn Fn() -> u64 + Send + Sync>;
