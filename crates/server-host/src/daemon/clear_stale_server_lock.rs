use super::dead_process_fault::dead_process_fault;
use super::ServerLock;
use ::host_lock::fault_log::FaultLog;
use ::host_lock::lockfile::{is_process_alive, remove_lock_if_unchanged, snapshot_lock, LockRemoval};
use std::path::Path;

pub fn clear_stale_server_lock(
    pid_file: &Path,
    expected: &str,
    allow_live_pid: bool,
    log: &dyn FaultLog,
) -> bool {
    let snapshot = match snapshot_lock(pid_file) {
        Ok(None) => return true,
        Ok(Some(snapshot)) => snapshot,
        Err(_) => return false,
    };
    if snapshot.raw != expected {
        return false;
    }
    let holder = ServerLock::decode(&snapshot.raw).filter(|lock| lock.pid > 0);
    let live = holder.as_ref().is_some_and(|lock| is_process_alive(lock.pid));
    if live && !allow_live_pid {
        return false;
    }
    let removal = remove_lock_if_unchanged(pid_file, &snapshot);
    dead_process_fault(log, pid_file, holder.is_some() && !live, removal);
    matches!(removal, LockRemoval::Removed | LockRemoval::Gone)
}
