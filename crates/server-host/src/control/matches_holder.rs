use crate::daemon::ServerLock;

pub(super) fn matches_holder(lock: &ServerLock, pid: u32, version: &str, unchanged: bool) -> bool {
    unchanged && lock.pid == pid && lock.version == version
}
