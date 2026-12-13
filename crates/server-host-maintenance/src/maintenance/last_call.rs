//! The latest client activity shared by every connection and the maintenance timer.

use std::sync::atomic::{AtomicU64, Ordering};

/// A forward-only epoch-millisecond timestamp; a wall-clock reversal cannot erase activity.
pub struct LastCall {
    pub(super) at_ms: AtomicU64,
}

impl LastCall {
    /// Initializes activity to `at_ms`, in epoch milliseconds.
    pub fn new(at_ms: u64) -> LastCall {
        LastCall { at_ms: AtomicU64::new(at_ms) }
    }

    /// Returns the latest stored activity timestamp in epoch milliseconds.
    pub fn at(&self) -> u64 {
        self.at_ms.load(Ordering::Relaxed)
    }

    /// Advances activity to `at_ms` if it is later than the stored timestamp.
    pub fn touch(&self, at_ms: u64) {
        self.at_ms.fetch_max(at_ms, Ordering::Relaxed);
    }
}
