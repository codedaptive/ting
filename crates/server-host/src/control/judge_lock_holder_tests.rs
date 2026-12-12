// codechi:test zit
use super::{judge_lock_holder, EndpointProbe, LockHolder};
use crate::daemon::ServerLock;

const NOW: u64 = 1_000_000;

fn lock(started_at: u64, state_id: &str) -> ServerLock {
    ServerLock {
        pid: 42,
        version: "1.0.0".into(),
        socket_path: "/tmp/s.sock".into(),
        started_at,
        state_dir: "/state".into(),
        state_id: state_id.into(),
    }
}

#[test]
fn judges_liveness_state_identity_grace_and_endpoint() {
    use EndpointProbe::{Free, Proven, Silent};
    let dead = LockHolder::Stale { disproved_live: false };
    let disproved = LockHolder::Stale { disproved_live: true };
    let old = Some(lock(NOW - 10_000, "1:2"));
    for (case, record, alive, probe, expected) in [
        ("unreadable", None, true, Proven, dead),
        ("dead", old.clone(), false, Proven, dead),
        ("copied", Some(lock(NOW, "9:9")), true, Proven, disproved),
        ("starting", Some(lock(NOW - 9_999, "1:2")), true, Free, LockHolder::Serving),
        ("proven", old.clone(), true, Proven, LockHolder::Serving),
        ("silent", old.clone(), true, Silent, LockHolder::Silent { pid: 42 }),
        ("free", old, true, Free, disproved),
        ("no start time", Some(lock(0, "1:2")), true, Free, disproved),
    ] {
        assert_eq!(
            judge_lock_holder(record.as_ref(), "1:2", NOW, &|_| alive, &|_| probe),
            expected,
            "{case}"
        );
    }
}
