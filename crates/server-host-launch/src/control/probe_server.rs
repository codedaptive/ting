//! Finding the running server.

use super::{probe_server_identity, read_server_lock};
use crate::daemon::ServerLock;
use crate::daemon::ServerPaths;
use ::host_lock::lockfile::is_process_alive;
use std::time::Duration;

/// How long the probe waits for the server's hello, as the fork's.
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

/// The server of `paths`' state dir, proven alive, as the fork's `probeServer`: the lock's pid is a live process
/// and its socket hello names that pid and the lock's version. None when there is no lock, its process is gone,
/// or it does not answer as the server (a reused pid, a server partway through shutdown).
pub fn probe_server(paths: &ServerPaths) -> Option<ServerLock> {
    let lock = read_server_lock(paths)?;
    (is_process_alive(lock.pid) && probe_server_identity(&lock, PROBE_TIMEOUT)).then_some(lock)
}
