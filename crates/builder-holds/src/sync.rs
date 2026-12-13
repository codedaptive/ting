use crate::hold::{Hold, HoldKey, HoldPhase};
use crate::indexed::rearm_watch;
use crate::service_shared::ServiceShared;
use std::path::Path;
use std::time::Duration;

/// The `sync`, `syncPaths` and `catchUpLayer` requests' reading of a root's hold: sync the held root under its
/// `generation`; for a root another process owns, `sync` answers no result, since that process syncs it, and
/// `syncPaths` and `catchUpLayer` fail with `LockUnavailable`; fail with `NotHeld` for a root the builder does not hold; or wait for a hold still
/// opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncHold {
    Sync { generation: u64 },
    Foreign,
    NotHeld,
    Wait,
}

impl SyncHold {
    /// What a `sync` or `syncPaths` does with `hold` while the service is `stopping` or not. An absent or closed hold,
    /// a failed open, and a hold still opening as the service stops are not held; a hold still opening otherwise is
    /// waited for. A held or foreign hold reads the same whether or not the service is stopping.
    pub fn of(hold: Option<&Hold>, stopping: bool) -> SyncHold {
        let Some(hold) = hold.filter(|hold| !hold.closed) else {
            return SyncHold::NotHeld;
        };
        match hold.phase {
            HoldPhase::Held => SyncHold::Sync { generation: hold.generation },
            HoldPhase::Foreign { .. } => SyncHold::Foreign,
            HoldPhase::Failed(_) => SyncHold::NotHeld,
            HoldPhase::Opening if stopping => SyncHold::NotHeld,
            HoldPhase::Opening => SyncHold::Wait,
        }
    }
}

/// How long the wait sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Returns once the hold of `root`'s index in `folder` has run its first catch-up ok, or that catch-up failed for good (the hold owes it,
/// and the next `ensure` queues it again: `hold_indexed`), at once when the root is not held, its open failed, another
/// process owns it, or the service stops. It never queues a catch-up itself. A hold whose open waits behind a running
/// job is waited for, as the fork's is. A watcher parked by lock contention is re-armed first.
pub fn caught_up(shared: &ServiceShared, root: &str, folder: Option<&str>) {
    let key = HoldKey::of(Path::new(root), folder);
    rearm_watch(shared, Path::new(root), folder);
    let mut state = shared.lock();
    loop {
        let done = match state.holds.get(&key) {
            None => true,
            Some(hold) => {
                hold.closed || hold.caught_up || hold.catch_up_owed || matches!(hold.phase, HoldPhase::Failed(_))
            }
        };
        if done || state.stopping {
            return;
        }
        state = shared.wait(state, RECHECK);
    }
}
