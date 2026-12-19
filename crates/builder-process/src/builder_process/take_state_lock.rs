use std::path::Path;

use super::server_pid_value::server_pid_value;
use super::state_lock::{StateLock, BUILDER_LOCK_FILE};
use super::stop_stale_builder::stop_holder;
use ::host_lock::fault_log::FaultLog;
use ::host_lock::lockfile::create_lock_file;
use ::host_lock::lockfile::process_start_time;
use ::host_lock::lockfile::snapshot_lock;

const ATTEMPTS: usize = 3;

pub(super) fn take_state_lock(state_dir: &Path, fault_log: &dyn FaultLog) -> Result<StateLock, String> {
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
        stop_holder(&path, Some(fault_log))?;
    }
    Err(format!("cannot take {}: other builders keep taking it", path.display()))
}

#[cfg(unix)]
fn server_pid() -> Option<u32> {
    Some(std::os::unix::process::parent_id())
}

#[cfg(not(unix))]
fn server_pid() -> Option<u32> {
    None
}
