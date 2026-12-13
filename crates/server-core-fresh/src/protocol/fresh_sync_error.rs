//! `FreshSyncError`: why a `FreshSync` sync (`sync_now`, `sync_within`, `sync_racing` or `sync_paths`) did not sync.

/// Why a fresh sync did not run to completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FreshSyncError {
    /// Another writer holds the root's lock; its message is kept.
    LockContended(String),
    /// The builder failed or is down; its message is kept.
    Failed(String),
    /// No builder can sync this session's roots.
    NoBuilder,
}
