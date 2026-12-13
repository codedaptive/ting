//! Judging the holder of the server lock.

use super::LockHolder;
use crate::daemon::ServerLock;

/// How long after its start a holder that does not answer yet is given to bind, as the fork's 10 s.
const STARTUP_GRACE_MS: u64 = 10_000;

/// Whether the record `existing` (None: unreadable) at the state dir with identity `state_id` names a live
/// server, as the fork's `startDaemonProcess` judges a lock it lost, at `now_ms`. A dead or unreadable holder
/// is stale. A live pid is the server when its record names this state dir and either it started under 10 s
/// ago (still binding) or `probe` proves it (its hello names the record's pid and version); otherwise the pid
/// is disproved: a pid the OS reused, or a record copied here with another state dir's live server.
pub fn judge_lock_holder(
    existing: Option<&ServerLock>,
    state_id: &str,
    now_ms: u64,
    is_alive: &dyn Fn(u32) -> bool,
    probe: &dyn Fn(&ServerLock) -> bool,
) -> LockHolder {
    let Some(lock) = existing.filter(|l| l.pid > 0 && is_alive(l.pid)) else {
        return LockHolder::Stale {
            disproved_live: false,
        };
    };
    let copied = lock.state_id != state_id;
    let starting = lock.started_at > 0
        && now_ms >= lock.started_at
        && now_ms - lock.started_at < STARTUP_GRACE_MS;
    if !copied && (starting || probe(lock)) {
        LockHolder::Serving
    } else {
        LockHolder::Stale {
            disproved_live: true,
        }
    }
}
