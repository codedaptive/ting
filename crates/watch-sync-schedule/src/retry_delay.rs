//! `retry_delay`: how long a failed sync waits before it is tried again. Used by the watch-sync driver and by the
//! builder queue's catch-up retry (`queue::retry_after`), which back off the same way.

use std::time::Duration;

/// The fork's `MAX_RETRY_BACKOFF_MS`: the backoff never sleeps absurdly long, whichever the failure mode.
pub(super) const MAX_RETRY_BACKOFF: Duration = Duration::from_secs(30);

/// The fork's exponential backoff after `retries` failures in a row: `base · 2^(retries − 1)`, capped at
/// `MAX_RETRY_BACKOFF`. Prolonged contention so waits longer and longer instead of hammering the lock. The watch
/// driver passes its debounce as `base` and the larger of its two failure streaks as `retries`, so interleaved
/// failures still back off.
pub fn retry_delay(base: Duration, retries: u32) -> Duration {
    let doublings = retries.saturating_sub(1).min(31);
    base.saturating_mul(1u32 << doublings).min(MAX_RETRY_BACKOFF)
}
