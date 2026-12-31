//! `SyncHold::of`: read a root's hold for a `sync` or `syncPaths` request.

use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::sync_hold::SyncHold;

impl SyncHold {
    /// What a `sync` or `syncPaths` does with `hold` while the service is `stopping` or not. An absent or closed hold,
    /// a failed open, and a hold still opening as the service stops are not held; a hold still opening otherwise is
    /// waited for. A held or foreign hold reads the same whether or not the service is stopping.
    pub(super) fn of(hold: Option<&Hold>, stopping: bool) -> SyncHold {
        let Some(hold) = hold.filter(|hold| !hold.closed) else {
            return SyncHold::NotHeld;
        };
        match hold.phase {
            HoldPhase::Held => SyncHold::Sync,
            HoldPhase::Foreign { .. } => SyncHold::Foreign,
            HoldPhase::Failed(_) => SyncHold::NotHeld,
            HoldPhase::Opening if stopping => SyncHold::NotHeld,
            HoldPhase::Opening => SyncHold::Wait,
        }
    }
}
