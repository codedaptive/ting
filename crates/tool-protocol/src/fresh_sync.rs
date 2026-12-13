//! How a tool requests a sync and receives its outcome.

use std::path::Path;
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// A way to bring one root's index up to date on demand, lent to a tool for one call through `SessionCall`: the
/// whole root (`sync_now`, `sync_within`, `sync_racing`) or named paths of it (`sync_paths`), after `hold` has had
/// the index builder hold the root.
pub trait FreshSync: Send + Sync {
    /// Have the index builder hold `root` before a sync of it. Returns once the builder has answered; the sync's
    /// own answer says what came of it. The default, for a handle with no builder, does nothing.
    fn hold(&self, _root: &Path) {}

    /// Sync `root` now and return when done, with the count of files the sync added, changed or removed. `0` is
    /// not proof the root is fresh: it also comes back, with nothing synced here, when another writer process
    /// holds the root (that process syncs it).
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError>;

    /// Sync `root`, returning by `within` when the handle can race its sync against that bound; the answer is
    /// `sync_now`'s. The default, for a handle that cannot race its sync, is `sync_now`, which waits for it.
    fn sync_within(&self, root: &Path, _within: Duration) -> Result<usize, FreshSyncError> {
        self.sync_now(root)
    }

    /// Sync `root` raced against `within`: `Done` with `sync_within`'s answer when it comes in time, or
    /// `StillRunning` with the receiver of the answer of a sync still running at the bound. The default, for a
    /// handle that cannot race its sync, is `Done` with `sync_within`'s answer, waited for.
    fn sync_racing(&self, root: &Path, within: Duration) -> FreshSyncRace {
        FreshSyncRace::Done(self.sync_within(root, within))
    }

    /// Sync the named root-relative `paths` of `root` now and return the builder's answer: the accepted paths,
    /// the refused ones each with its reason, and how many files the sync added, changed or removed. The accepted
    /// and refused lists are the shape `changed` answers in (server spec rule 38). The default, for a handle with no
    /// builder, is `NoBuilder`.
    fn sync_paths(&self, _root: &Path, _paths: &[String]) -> Result<crate::PathsSync, FreshSyncError> {
        Err(FreshSyncError::NoBuilder)
    }
}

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

/// `Done`: the sync's answer came within the bound, as `sync_now` answers. `StillRunning`: the bound passed first;
/// the sync keeps running, and the receiver yields its answer when it ends, or disconnects if it ends with none.
pub enum FreshSyncRace {
    Done(Result<usize, FreshSyncError>),
    StillRunning(Receiver<Result<usize, FreshSyncError>>),
}
