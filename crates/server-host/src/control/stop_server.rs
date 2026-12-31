#[cfg(windows)]
use super::request_windows_stop::request_windows_stop;
use super::{probe_server_identity, StopOutcome, StopReport};
use crate::daemon::is_older_release;
use crate::daemon::ServerLock;
use crate::daemon::ServerPaths;
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::lockfile::remove_lock_if_unchanged;
use ::host_lock::lockfile::snapshot_lock;
use ::host_lock::lockfile::LockSnapshot;
use std::time::{Duration, Instant};

pub(super) const PROBE_TIMEOUT: Duration = Duration::from_secs(1);
/// How often the wait for the signalled server looks again.
const POLL: Duration = Duration::from_millis(50);

pub fn stop_server(
    paths: &ServerPaths,
    only_if_older_than: Option<&str>,
    grace: Duration,
) -> StopReport {
    let snapshot = snapshot_lock(&paths.pid_file).ok().flatten();
    let lock = snapshot
        .as_ref()
        .and_then(|s| ServerLock::decode(&s.raw))
        .filter(|l| l.state_id == paths.state_id);
    let (Some(snapshot), Some(lock)) = (snapshot, lock) else {
        return report(StopOutcome::NotRunning, None);
    };
    let outcome = if !is_process_alive(lock.pid) {
        StopOutcome::NotRunning
    } else if !probe_server_identity(&lock, PROBE_TIMEOUT) {
        StopOutcome::Unverified
    } else if only_if_older_than.is_some_and(|than| !is_older_release(&lock.version, than)) {
        StopOutcome::Kept
    } else if snapshot_lock(&paths.pid_file).ok().flatten().as_ref() != Some(&snapshot) {
        StopOutcome::Unverified
    } else {
        end_holder(paths, &lock, &snapshot, grace)
    };
    report(outcome, Some(&lock))
}

fn end_holder(
    paths: &ServerPaths,
    lock: &ServerLock,
    snapshot: &LockSnapshot,
    grace: Duration,
) -> StopOutcome {
    #[cfg(unix)]
    let ended = {
        terminate(lock.pid);
        if wait_for_exit(lock.pid, grace) {
            StopOutcome::Stopped
        } else {
            StopOutcome::StillRunning
        }
    };
    #[cfg(windows)]
    let ended = request_windows_stop(paths, lock, snapshot, grace);
    if ended == StopOutcome::Stopped
        && snapshot_lock(&paths.pid_file).ok().flatten().as_ref() == Some(snapshot)
    {
        for socket in &paths.sockets {
            let _ = std::fs::remove_file(socket);
        }
        remove_lock_if_unchanged(&paths.pid_file, snapshot);
    }
    ended
}

fn report(outcome: StopOutcome, lock: Option<&ServerLock>) -> StopReport {
    StopReport {
        outcome,
        pid: lock.map(|l| l.pid),
        version: lock.map(|l| l.version.clone()),
    }
}

#[cfg(unix)]
fn terminate(pid: u32) {
    if let Ok(pid) = libc::pid_t::try_from(pid) {
        // SAFETY: kill only sends a signal; a pid that has exited meanwhile gives ESRCH, which is ignored.
        unsafe { libc::kill(pid, libc::SIGTERM) };
    }
}

pub(super) fn wait_for_exit(pid: u32, grace: Duration) -> bool {
    let deadline = Instant::now() + grace;
    while Instant::now() < deadline {
        if !is_process_alive(pid) {
            return true;
        }
        std::thread::sleep(POLL);
    }
    !is_process_alive(pid)
}
