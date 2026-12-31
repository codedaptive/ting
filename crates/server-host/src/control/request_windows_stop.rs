use super::matches_holder::matches_holder;
use super::stop_server::{wait_for_exit, PROBE_TIMEOUT};
use super::{probe_server_identity, StopOutcome};
use crate::daemon::{ServerLock, ServerPaths, TING};
use crate::supervise::taskkill_process;
use ::host_lock::lockfile::{is_process_alive, snapshot_lock, LockSnapshot};
use std::cell::Cell;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const FORCED_EXIT_WAIT: Duration = Duration::from_secs(1);

pub(super) fn request_windows_stop(
    paths: &ServerPaths,
    lock: &ServerLock,
    snapshot: &LockSnapshot,
    grace: Duration,
) -> StopOutcome {
    let deadline = Instant::now() + grace;
    let unchanged = || snapshot_lock(&paths.pid_file).ok().flatten().as_ref() == Some(snapshot);
    let proven = ServerPaths {
        sockets: vec![PathBuf::from(&lock.socket_path)],
        ..paths.clone()
    };
    let hello = serde_json::json!({"ccting_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null, "tools": ""});
    let rejected = Cell::new(false);
    let _ = ccsrv_relay::stop_server(
        &TING,
        &(&proven).into(),
        &hello.to_string(),
        &|server| {
            let held = matches_holder(lock, server.pid, &server.version, unchanged());
            rejected.set(!held);
            held
        },
        deadline,
    );
    if rejected.get() {
        return StopOutcome::Unverified;
    }
    if wait_for_exit(lock.pid, deadline.saturating_duration_since(Instant::now())) {
        return StopOutcome::Stopped;
    }
    if !unchanged() {
        return StopOutcome::StillRunning;
    }
    if !probe_server_identity(lock, PROBE_TIMEOUT) || !unchanged() {
        return if is_process_alive(lock.pid) {
            StopOutcome::Unverified
        } else {
            StopOutcome::Stopped
        };
    }
    taskkill_process(lock.pid);
    if wait_for_exit(lock.pid, FORCED_EXIT_WAIT) {
        StopOutcome::Stopped
    } else {
        StopOutcome::StillRunning
    }
}
