// codechi:test zit
use super::{judge_lock_holder, LockHolder};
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

fn judge(existing: Option<&ServerLock>, alive: bool, answers: bool) -> LockHolder {
    judge_lock_holder(existing, "1:2", NOW, &|_| alive, &|_| answers)
}

#[test]
fn a_live_holder_that_answers_or_is_still_starting_is_the_server() {
    assert_eq!(
        judge(Some(&lock(1, "1:2")), true, true),
        LockHolder::Serving
    );
    // Started 5 s ago and not answering yet: given time to bind.
    assert_eq!(
        judge(Some(&lock(NOW - 5_000, "1:2")), true, false),
        LockHolder::Serving
    );
}

#[test]
fn a_dead_or_unreadable_holder_is_stale() {
    assert_eq!(
        judge(Some(&lock(1, "1:2")), false, true),
        LockHolder::Stale {
            disproved_live: false
        }
    );
    assert_eq!(
        judge(None, true, true),
        LockHolder::Stale {
            disproved_live: false
        }
    );
}

#[test]
fn a_live_pid_that_does_not_answer_or_a_copied_record_is_disproved() {
    // Started long ago (or with no start time) and no matching hello: a reused pid.
    assert_eq!(
        judge(Some(&lock(1, "1:2")), true, false),
        LockHolder::Stale {
            disproved_live: true
        }
    );
    assert_eq!(
        judge(Some(&lock(0, "1:2")), true, false),
        LockHolder::Stale {
            disproved_live: true
        }
    );
    // Another state dir's record, copied here: its live pid is the source's server, whatever it answers.
    assert_eq!(
        judge(Some(&lock(NOW, "9:9")), true, true),
        LockHolder::Stale {
            disproved_live: true
        }
    );
}
