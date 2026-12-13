//! A lock record for a socket with no listener.

use server_host_proxy::daemon::{ServerLock, ServerPaths};

/// Writes a lock record for `paths` naming `pid` and `version`, started long ago, on a socket nothing serves.
pub fn write_lock(paths: &ServerPaths, pid: u32, version: &str) -> ServerLock {
    let lock = ServerLock {
        pid,
        version: version.into(),
        socket_path: paths.state_dir.join("nothing.sock").display().to_string(),
        started_at: 1,
        state_dir: paths.state_dir.display().to_string(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    lock
}
