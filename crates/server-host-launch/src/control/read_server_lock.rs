//! Reading the server lock from outside.

use crate::daemon::ServerLock;
use crate::daemon::ServerPaths;

/// The record in `paths`' lock, or None when there is none, it cannot be read or decoded, or it names another
/// state dir (a record copied here with its source's state dir: the server it names is never this one's), as
/// the fork's `readServerLock`. "Another" is judged by the directory's identity, never its path.
pub fn read_server_lock(paths: &ServerPaths) -> Option<ServerLock> {
    let raw = std::fs::read_to_string(&paths.pid_file).ok()?;
    ServerLock::decode(&raw).filter(|lock| lock.state_id == paths.state_id)
}
