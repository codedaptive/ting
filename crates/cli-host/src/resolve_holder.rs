use ::host_lock::lockfile::is_process_alive;
use ::server_host::control::{judge_lock_holder, probe_lock_endpoint, LockHolder};
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);
use ::server_host::daemon::{clear_stale_server_lock, ServerLock, ServerPaths};
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) fn resolve_holder(
    paths: &ServerPaths,
    existing: Option<&ServerLock>,
    contents: Option<&str>,
    faults: &dyn ::host_lock::fault_log::FaultLog,
    errors: &mut dyn Write,
) -> Option<i32> {
    match judge_lock_holder(existing, &paths.state_id, now_ms(), &is_process_alive, &|lock| {
        probe_lock_endpoint(lock, PROBE_TIMEOUT)
    }) {
        LockHolder::Serving => {
            let pid = existing.map_or("unknown".to_string(), |l| l.pid.to_string());
            let _ = writeln!(
                errors,
                "[Ting daemon] Another server (pid {pid}) already holds the lock; exiting."
            );
            Some(0)
        }
        LockHolder::Silent { pid } => {
            let _ = writeln!(
                errors,
                "[Ting daemon] Another server (pid {pid}) holds this state dir's socket but did not answer within 1 s; not starting a second server."
            );
            Some(1)
        }
        LockHolder::Stale { disproved_live } => {
            if let Some(contents) = contents {
                clear_stale_server_lock(&paths.pid_file, contents, disproved_live, faults);
            }
            None
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
