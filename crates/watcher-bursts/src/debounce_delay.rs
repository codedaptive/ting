//! `debounce_delay`: how long the watcher waits after an event before emitting the burst.

use std::time::Duration;

/// A burst this small is emitted after the quick quiet window instead of the full debounce: a lone save (or an
/// editor and its test file) goes through near-instantly, while a bigger burst keeps the full window and coalesces.
const QUICK_MAX_PENDING: usize = 2;
const QUICK_QUIET: Duration = Duration::from_millis(300);
/// The quick window's floor, the shortest debounce the env override accepts.
const QUICK_FLOOR: Duration = Duration::from_millis(100);

/// The fork's adaptive debounce: the quick window (300 ms, never above the configured debounce, never below
/// 100 ms) for up to two pending paths, else the full `debounce`. Re-armed on every event, so it is trailing-edge:
/// a burst that grows past two paths inside the quick window extends to the full one.
pub fn debounce_delay(pending: usize, debounce: Duration) -> Duration {
    if pending <= QUICK_MAX_PENDING {
        QUICK_QUIET.min(debounce).max(QUICK_FLOOR)
    } else {
        debounce
    }
}
