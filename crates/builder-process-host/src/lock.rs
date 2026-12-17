use ccsrv_lock::lockfile::{
    create_lock_file, is_process_alive, process_start_time, remove_lock_if_unchanged, snapshot_lock, LockSnapshot,
};
use std::path::{Path, PathBuf};

/// The lock's name in the state folder. It is the fork's `builder.pid` (who the builder is and whose server it
/// serves), made a lock: created exclusively, so one builder runs per state folder.
pub(crate) const BUILDER_LOCK_FILE: &str = "builder.pid";

/// `builder.pid` as this process created it: the path, and the snapshot it was created as, so dropping the lock
/// removes it only while it is still that file (see `take_state_lock`).
#[derive(Debug)]
pub(crate) struct StateLock {
    pub(crate) path: PathBuf,
    pub(crate) mine: Option<LockSnapshot>,
}

impl Drop for StateLock {
    /// Removes `builder.pid` only while it is still the file this process created (the fork's `removePidFile`: a
    /// newer builder's file is not ours to delete).
    fn drop(&mut self) {
        if let (Some(mine), Ok(Some(now))) = (&self.mine, snapshot_lock(&self.path)) {
            if &now == mine {
                let _ = std::fs::remove_file(&self.path);
            }
        }
    }
}

/// Creates tried before giving up: a stale lock is removed and the create tried again, and a removal another taker
/// won (or a lock gone between the create and the read) takes one more round.
const ATTEMPTS: usize = 3;

/// Creates `<state_dir>/builder.pid` exclusively (`create_lock_file`), its body `{"pid", "serverPid",
/// "startTime"}`: this process, on unix its parent (the server that started it) and elsewhere `null`, and this
/// process's OS start time. A lock already there is judged from one read: it is live while its pid is alive, is not
/// this process (a leftover of an earlier process with this pid) and, when it carries a start time, that pid still
/// has it (a pid the OS gave to another process is not the builder). A stale lock is removed only while it is still
/// the file judged (`remove_lock_if_unchanged`). `Err` names the live builder, or the failure, when the folder
/// cannot be taken.
pub(crate) fn take_state_lock(state_dir: &Path) -> Result<StateLock, String> {
    let path = state_dir.join(BUILDER_LOCK_FILE);
    let pid = std::process::id();
    let body = serde_json::json!({
        "pid": pid,
        "serverPid": server_pid_value(server_pid()),
        "startTime": process_start_time(pid),
    })
    .to_string();
    let failed = |e: std::io::Error| format!("cannot take {}: {e}", path.display());
    for _ in 0..ATTEMPTS {
        if create_lock_file(&path, &body).map_err(failed)? {
            let mine = snapshot_lock(&path).ok().flatten();
            return Ok(StateLock { path, mine });
        }
        let Some(judged) = snapshot_lock(&path).map_err(failed)? else { continue };
        if let Some(holder) = live_holder(&judged) {
            return Err(format!("another index builder (pid {holder}) runs on this state folder: {}", path.display()));
        }
        remove_lock_if_unchanged(&path, &judged);
    }
    Err(format!("cannot take {}: other builders keep taking it", path.display()))
}

/// This process's parent, the server that started it.
#[cfg(unix)]
fn server_pid() -> Option<u32> {
    Some(std::os::unix::process::parent_id())
}

/// `None`: std gives no parent pid off unix, and nothing in production reads `serverPid`; the record keeps it so its
/// keys stay the fork's.
#[cfg(not(unix))]
fn server_pid() -> Option<u32> {
    None
}

/// The pid of the live builder `lock` names, `None` when the lock is stale. A body that is not a builder's record
/// is stale: the lock is created whole, so no builder ever left one half written.
fn live_holder(lock: &LockSnapshot) -> Option<u32> {
    let record: serde_json::Value = serde_json::from_str(&lock.raw).ok()?;
    let pid = u32::try_from(record.get("pid")?.as_u64()?).ok()?;
    if pid == std::process::id() || !is_process_alive(pid) {
        return None;
    }
    match (record.get("startTime").and_then(|v| v.as_str()), process_start_time(pid)) {
        (Some(recorded), Some(now)) if recorded != now => None,
        _ => Some(pid),
    }
}

/// `Some(n)` is the JSON number `n`; `None` is JSON `null`.
pub(crate) fn server_pid_value(pid: Option<u32>) -> serde_json::Value {
    pid.map_or(serde_json::Value::Null, serde_json::Value::from)
}
