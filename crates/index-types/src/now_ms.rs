//! `now_ms`: the clock reading a build or a sync stamps its rows with.

use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since the epoch now; 0 when the clock is before the epoch.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}
