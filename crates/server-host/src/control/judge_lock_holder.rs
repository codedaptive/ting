use super::{EndpointProbe, LockHolder};
use crate::daemon::ServerLock;

const STARTUP_GRACE_MS: u64 = 10_000;

pub fn judge_lock_holder(
    existing: Option<&ServerLock>,
    state_id: &str,
    now_ms: u64,
    is_alive: &dyn Fn(u32) -> bool,
    probe: &dyn Fn(&ServerLock) -> EndpointProbe,
) -> LockHolder {
    let Some(lock) = existing.filter(|l| l.pid > 0 && is_alive(l.pid)) else {
        return LockHolder::Stale {
            disproved_live: false,
        };
    };
    let disproved = LockHolder::Stale {
        disproved_live: true,
    };
    if lock.state_id != state_id {
        return disproved;
    }
    if lock.started_at > 0
        && now_ms >= lock.started_at
        && now_ms - lock.started_at < STARTUP_GRACE_MS
    {
        return LockHolder::Serving;
    }
    match probe(lock) {
        EndpointProbe::Proven => LockHolder::Serving,
        EndpointProbe::Silent => LockHolder::Silent { pid: lock.pid },
        EndpointProbe::Free => disproved,
    }
}
