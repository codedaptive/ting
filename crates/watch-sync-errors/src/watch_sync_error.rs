//! `WatchSyncError`: how a watch-driven sync run failed, as the driver tells the modes apart.

/// The failure modes of a watcher's `syncFn` (the fork's two, plus the builder's `NotHeld`). Each carries the message
/// to log or show; callers match the variant, never the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchSyncError {
    /// The fork's `LockUnavailableError`: another writer holds the index, so the sync made no progress. Quiet
    /// (never `on_sync_error`), retried with backoff, degraded past `MAX_LOCK_RETRIES`, and the only mode a later
    /// `rearm_after_lock_contention` recovers from.
    LockUnavailable(String),
    /// Any other failure (a store write, a corrupt file, an out-of-memory resolution): reported per attempt
    /// through `on_sync_error`, retried with backoff, degraded past `MAX_SYNC_FAILURE_RETRIES`.
    Failed(String),
    /// The index builder does not hold the root: it is absent, closed, its open failed, or it was asked for while
    /// still opening as the builder stops. The driver treats it exactly as `Failed`.
    NotHeld(String),
}

impl WatchSyncError {
    /// The message, whichever the mode.
    pub fn message(&self) -> &str {
        match self {
            WatchSyncError::LockUnavailable(message)
            | WatchSyncError::Failed(message)
            | WatchSyncError::NotHeld(message) => message,
        }
    }
}
