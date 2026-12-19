use super::dead_process_fault::dead_process_fault;
use super::ServerPaths;
use ::host_lock::fault_log::FaultLog;
use ::host_lock::lockfile::{is_process_alive, remove_lock_if_unchanged, snapshot_lock};
use serde::Deserialize;

#[derive(Deserialize)]
struct Holder {
    pid: u32,
}

pub fn clear_dead_pid_files(paths: &ServerPaths, log: &dyn FaultLog) {
    for file in [&paths.pid_file, &paths.state_dir.join("builder.pid")] {
        let Ok(Some(snapshot)) = snapshot_lock(file) else {
            continue;
        };
        let Ok(holder) = serde_json::from_str::<Holder>(&snapshot.raw) else {
            continue;
        };
        if holder.pid != 0 && !is_process_alive(holder.pid) {
            dead_process_fault(log, file, true, remove_lock_if_unchanged(file, &snapshot));
        }
    }
}
