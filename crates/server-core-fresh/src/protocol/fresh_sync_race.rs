//! `FreshSyncRace`: one `FreshSync` sync raced against a bound (`FreshSync::sync_racing`).

use super::FreshSyncError;
use std::sync::mpsc::Receiver;

/// `Done`: the sync's answer came within the bound, as `sync_now` answers. `StillRunning`: the bound passed first;
/// the sync keeps running, and the receiver yields its answer when it ends, or disconnects if it ends with none.
pub enum FreshSyncRace {
    Done(Result<usize, FreshSyncError>),
    StillRunning(Receiver<Result<usize, FreshSyncError>>),
}
