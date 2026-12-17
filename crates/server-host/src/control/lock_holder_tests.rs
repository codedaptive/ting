// codechi:test zut
use super::LockHolder;

#[test]
fn a_stale_lock_says_whether_a_live_pid_was_disproved() {
    assert_ne!(
        LockHolder::Serving,
        LockHolder::Stale {
            disproved_live: false
        }
    );
    assert_ne!(
        LockHolder::Stale {
            disproved_live: true
        },
        LockHolder::Stale {
            disproved_live: false
        }
    );
}
