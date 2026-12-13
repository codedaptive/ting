//! `repair_lock`: take a project's stale `ccting.lock` out (the fork's `repairLock`, lock-repair.ts at `4fdda779`).

use cli_index_holder::live_holder;
use cli_index_holder::LockRepair;
use cli_index_holder::removal_outcome;
use ::host_lock::lockfile::{is_process_alive, remove_lock_if_unchanged, snapshot_lock};
use ::host_lock::writer::is_foreign_lock_record;
use ::store::location::index_dir;
use std::path::Path;

/// The index folder's lock file. Ting's index writes take no such lock; `unlock` removes a stale `ccting.lock`
/// exactly as the fork's does.
const LOCK_FILE: &str = "ccting.lock";

/// Judges `<index dir>/ccting.lock` from one snapshot and removes it only when stale: no lock is `None`; a live
/// holder (`live_holder`, with host-lock's foreign-record rule and liveness probe) is `Held`; otherwise host-lock's
/// `remove_lock_if_unchanged` removes it under the takeover guard, and its outcome decides (`removal_outcome`). A
/// lock that exists and cannot be read (a directory, no permission) is the error, and nothing is removed.
pub fn repair_lock(project_root: &Path) -> std::io::Result<LockRepair> {
    let lock_path = index_dir(project_root).join(LOCK_FILE);
    let Some(snapshot) = snapshot_lock(&lock_path)? else {
        return Ok(LockRepair::None { lock_path });
    };
    let holder = live_holder(&snapshot.raw, &|record| is_foreign_lock_record(record, project_root), &is_process_alive);
    Ok(match holder {
        Some(pid) => LockRepair::Held {
            message: format!("{} is held by a live process (pid {pid}); nothing removed.", lock_path.display()),
            lock_path,
            pid,
        },
        None => removal_outcome(&lock_path, remove_lock_if_unchanged(&lock_path, &snapshot)),
    })
}
