//! Process-wide default measurement bound, stored in nanoseconds.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The fork's `MEASURE_TIMEOUT_MS` (`src/mcp/index-freshness.ts`): its change count may fall back to a full scan of
/// a huge tree, and a status answer must not wait on it.
const MEASURE_TIMEOUT: Duration = Duration::from_millis(8_000);

static DEFAULT_MEASUREMENT_TIMEOUT: AtomicU64 = AtomicU64::new(MEASURE_TIMEOUT.as_nanos() as u64);

/// Read the current bound without synchronizing unrelated state.
pub(super) fn default_timeout() -> Duration {
    Duration::from_nanos(DEFAULT_MEASUREMENT_TIMEOUT.load(Ordering::Relaxed))
}

/// Sets the bound every later `ChangesSinceIndexOptions::default()` uses, process-wide (the fork's `timeoutMs`).
/// Options already built keep their timeout. Values above `u64::MAX` nanoseconds saturate at that limit.
/// This is meant for test processes; production never calls it, so the default stays the fork's eight seconds.
pub fn set_default_measurement_timeout(timeout: Duration) {
    let nanos = u64::try_from(timeout.as_nanos()).unwrap_or(u64::MAX);
    DEFAULT_MEASUREMENT_TIMEOUT.store(nanos, Ordering::Relaxed);
}
