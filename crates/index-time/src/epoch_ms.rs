//! `epoch_ms`: the clock reading a build or a sync stamps its rows with.

use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since the epoch at `time`; 0 when the clock is before the epoch.
pub fn epoch_ms(time: SystemTime) -> i64 {
    time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}
