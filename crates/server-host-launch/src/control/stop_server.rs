//! Stopping the server from outside it.
//!
//! On unix uses `unsafe` once: libc's `kill` to send SIGTERM, since std can only signal a process it spawned
//! itself.

use super::{probe_server_identity, StopOutcome, StopReport};
use crate::daemon::is_older_release;
use crate::daemon::ServerLock;
use crate::daemon::ServerPaths;
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::lockfile::remove_lock_if_unchanged;
use ::host_lock::lockfile::snapshot_lock;
use std::time::{Duration, Instant};
// Off unix there is no graceful stop signal: the process is ended outright.
#[cfg(not(unix))]
use crate::supervise::taskkill_process as terminate;

/// How long the probe waits for the server's hello before calling it unverified, as the fork's.
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);
/// How often the wait for the signalled server looks again.
const POLL: Duration = Duration::from_millis(50);

/// Stops the server of `paths`' state dir, as the fork's `stopServer`: proves it by its socket hello, sends
/// SIGTERM (its graceful shutdown; off unix it is killed) and waits up to `grace` for the pid to go. A pid that
/// fails the proof is never signalled. With `only_if_older_than` it is the launcher's replace step: a server of
/// the same, a newer or an unknown release is `Kept`. The lock is read once and acted on only while it is still
/// that record. A server that stopped removes its own lock and socket; what it could not remove is swept here
/// (the sockets first, then the lock, both only while the lock is still the stopped record).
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
        // The probe took time: act only on the record that was proven.
        StopOutcome::Unverified
    } else {
        terminate(lock.pid);
        if !wait_for_exit(lock.pid, grace) {
            StopOutcome::StillRunning
        } else {
            if snapshot_lock(&paths.pid_file).ok().flatten().as_ref() == Some(&snapshot) {
                for socket in &paths.sockets {
                    let _ = std::fs::remove_file(socket);
                }
                remove_lock_if_unchanged(&paths.pid_file, &snapshot);
            }
            StopOutcome::Stopped
        }
    };
    report(outcome, Some(&lock))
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

fn wait_for_exit(pid: u32, grace: Duration) -> bool {
    let deadline = Instant::now() + grace;
    while Instant::now() < deadline {
        if !is_process_alive(pid) {
            return true;
        }
        std::thread::sleep(POLL);
    }
    !is_process_alive(pid)
}
