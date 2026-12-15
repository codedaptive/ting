//! `SyncRunner`: the sync a `WatchSync` runs for each change set.

use ::source_model::ScopeIgnore;
use watcher_bursts::ChangeSet;
use index_data::SyncResult;
use resolve_store_results::StoreResolution;

/// Runs one sync on the driver's thread: the change set to reconcile (a full rescan when it says so) and the
/// watcher's current scope matcher to judge named paths by (`sync_paths`' `scope`; `None` when the watcher is not
/// running). `sync_with_store` is the store-backed one; a host builds the closure around its store, options and
/// search sink, and a test injects failures through it. Contention is `WatchSyncError::LockUnavailable`.
pub type SyncRunner =
    Box<dyn FnMut(&ChangeSet, Option<&ScopeIgnore>) -> Result<SyncResult<StoreResolution>, super::WatchSyncError> + Send>;
