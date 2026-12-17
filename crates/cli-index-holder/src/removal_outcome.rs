//! `removal_outcome`: what a stale lock's removal means for `unlock` (the fork's `repairLock` switch,
//! lock-repair.ts at `4fdda779`).

use super::lock_repair::LockRepair;
use ::ccsrv_lock::lockfile::LockRemoval;
use ::shared::PROGRAM_NAME;
use std::path::Path;

/// Maps `remove_lock_if_unchanged`'s outcome for `lock_path`: `Removed` is removed; `Gone` (released between the
/// read and the removal) is nothing left to take out; `Changed` and `Busy` are contention, with the message telling
/// the user to run `unlock` again.
pub fn removal_outcome(lock_path: &Path, removal: LockRemoval) -> LockRepair {
    let lock_path = lock_path.to_path_buf();
    let contended = |why: &str| LockRepair::Contended {
        message: format!("{} {why}; nothing removed. Run `{PROGRAM_NAME} unlock` again.", lock_path.display()),
        lock_path: lock_path.clone(),
    };
    match removal {
        LockRemoval::Removed => LockRepair::Removed { lock_path },
        LockRemoval::Gone => LockRepair::None { lock_path },
        LockRemoval::Changed => contended("changed while it was being checked, so a process may have taken it"),
        LockRemoval::Busy => contended("is being taken over by another process"),
    }
}
